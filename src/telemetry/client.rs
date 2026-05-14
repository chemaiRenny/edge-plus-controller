//! # Elevate Cloud Client
//!
//! Thin protocol adapter: wraps any `Read + Write` TCP stream and speaks
//! Elevate v2 (announce → challenge-response → publish).
//!
//! Ported from `elevate-firmware-esp/src/client.rs` and made generic over the
//! underlying stream type, so the same code runs over `eg915u::TcpStream` on
//! ESP32-S3 and over any stub stream in the simulation build.
//!
//! ## Phase 6 scope
//!
//! This is the minimal path: connect, handshake, publish, disconnect.
//! Concurrent split (for device-request handling during publish) and the
//! `ChunkedPacketWriter` are deferred to Phase 7.

use core::mem::size_of;

use elevate_protocol::{
    unversioned::Announce,
    v2::{self, MessageKind},
    Crypto, DeviceId, ProtocolError,
};
use embassy_time::{with_timeout, Duration};
use embedded_io_async::{Read, Write};
use scroll::{Endian, Pread, Pwrite};

// ─── Constants ────────────────────────────────────────────────────────────────

const ENDIAN: Endian = Endian::Big;

/// Max size of a decrypted inbound message.
const READ_BUFFER_LEN: usize = 1024 * 4;

/// Max size of one outbound packet (plain + ciphertext overhead).
/// Must be >= largest message body + 16 bytes AES padding + 4-byte length.
const WRITE_BUFFER_LEN: usize = 512;

/// Timeout for a single write operation. Writes to the modem complete in
/// milliseconds on a healthy connection; 5s gives margin without a long stall.
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

/// Timeout for a single read operation. Server responses can take longer
/// (challenge arrives after server processes announce), so allow more headroom.
const READ_TIMEOUT: Duration = Duration::from_secs(20);

// ─── Error ────────────────────────────────────────────────────────────────────

/// Errors that can occur during a cloud session.
#[derive(defmt::Format)]
pub enum ClientError {
    Protocol(#[defmt(Debug2Format)] ProtocolError),
    /// Stream read or write failure.
    Io,
    /// Unexpected message during the handshake.
    Handshake,
    /// Message body exceeds the read buffer.
    BufferOverflow,
    /// Crypto encrypt / decrypt failure.
    Crypto,
}

impl From<ProtocolError> for ClientError {
    fn from(e: ProtocolError) -> Self {
        ClientError::Protocol(e)
    }
}

impl From<scroll::Error> for ClientError {
    fn from(_: scroll::Error) -> Self {
        ClientError::BufferOverflow
    }
}

impl<E> From<embedded_io_async::ReadExactError<E>> for ClientError {
    fn from(e: embedded_io_async::ReadExactError<E>) -> Self {
        match e {
            embedded_io_async::ReadExactError::UnexpectedEof
            | embedded_io_async::ReadExactError::Other(_) => ClientError::Io,
        }
    }
}

// ─── ElevateClient ────────────────────────────────────────────────────────────

/// An authenticated Elevate v2 session over a generic TCP stream.
///
/// Constructed by [`ElevateClient::connect_stream`] which performs the
/// Announce → ChallengeRequest → ChallengeResponse handshake.
pub struct ElevateClient<T, C> {
    connection: T,
    read_buffer: [u8; READ_BUFFER_LEN],
    crypto: C,
}

impl<T: Read + Write, C: Crypto> ElevateClient<T, C> {
    /// Perform the Elevate v2 handshake over `stream` and return a ready
    /// session.
    ///
    /// # Arguments
    ///
    /// - `stream`      — Open TCP connection to the Elevate broker.
    /// - `device_id`   — Factory-provisioned device UUID.
    /// - `imei`        — Modem IMEI (15-digit ASCII). When `Some`, sends an
    ///                   IMEI-based announce instead of a device-UUID announce.
    ///                   The main Elevate data server resolves the PSK by IMEI.
    /// - `nonce_bytes` — 32-byte per-session nonce (must be unique per connect;
    ///                   used as the session key in the AES-CBC scheme).
    /// - `crypto`      — Initialised `AesCrypto` constructed from the device
    ///                   PSK + this same nonce.
    pub async fn connect_stream(
        mut stream: T,
        device_id: DeviceId,
        imei: Option<&str>,
        nonce_bytes: [u8; 32],
        crypto: C,
    ) -> Result<Self, ClientError> {
        // Step 1: send Announce (unencrypted).
        // When an IMEI is available use the IMEI-based announce format, which
        // matches how roam-edge-xl connects to the main data server.  The server
        // uses the IMEI to look up the shared PSK rather than the device UUID.
        let mut write_buf = [0u8; WRITE_BUFFER_LEN];
        let size_len = size_of::<u32>();
        let body_len = if let Some(imei) = imei {
            let mut n =
                write_buf[size_len..].pwrite_with(MessageKind::Announce as u8, 0, ENDIAN)?;
            n += write_buf[size_len + n..].pwrite_with(v2::PROTOCOL_VERSION, 0, ENDIAN)?;
            n += write_buf[size_len + n..].pwrite_with(imei.as_bytes(), 0, ())?;
            n += write_buf[size_len + n..].pwrite_with(&nonce_bytes[..], 0, ())?;
            n
        } else {
            let announce = v2::Message::from_payload(v2::Payload::Announce(Announce {
                protocol_version: v2::PROTOCOL_VERSION,
                device_id,
                nonce: nonce_bytes,
            }));
            write_buf[size_len..].pwrite_with(&announce, 0, ENDIAN)?
        };
        write_buf.pwrite_with::<u32>(body_len as u32, 0, ENDIAN)?;
        with_timeout(WRITE_TIMEOUT, stream.write_all(&write_buf[..size_len + body_len]))
            .await
            .map_err(|_timeout| ClientError::Io)?
            .map_err(|_| ClientError::Io)?;

        defmt::info!("ElevateClient: announce sent");

        let mut client = ElevateClient {
            connection: stream,
            read_buffer: [0u8; READ_BUFFER_LEN],
            crypto,
        };

        // Step 2: receive ChallengeRequest (encrypted by server).
        // 20-second timeout matches roam-edge-xl; without it a silent server
        // rejection hangs the publish loop forever.
        let challenge: [u8; 64] = {
            let message = with_timeout(READ_TIMEOUT, client.receive())
                .await
                .map_err(|_timeout| ClientError::Handshake)??;
            match message.payload() {
                v2::Payload::ChallengeRequest(cr) => cr.challenge,
                _ => return Err(ClientError::Handshake),
            }
        };

        defmt::info!("ElevateClient: challenge received");

        // Step 3: send ChallengeResponse (encrypted)
        let response =
            v2::Message::from_payload(v2::Payload::ChallengeResponse(v2::ChallengeResponse {
                challenge,
            }));
        client.send(&response).await?;

        defmt::info!("ElevateClient: handshake complete");
        Ok(client)
    }

    /// Send an encrypted `v2::Message`.
    pub async fn send(&mut self, message: &v2::Message<'_>) -> Result<(), ClientError> {
        let mut write_buf = [0u8; WRITE_BUFFER_LEN];
        let size_len = size_of::<u32>();
        let unencrypted_len = write_buf[size_len..].pwrite_with(message, 0, ENDIAN)?;
        let body_len = self
            .crypto
            .encrypt(&mut write_buf[size_len..], unencrypted_len)
            .map_err(|_| ClientError::Crypto)?
            .len();
        write_buf.pwrite_with::<u32>(body_len as u32, 0, ENDIAN)?;
        with_timeout(
            WRITE_TIMEOUT,
            self.connection.write_all(&write_buf[..size_len + body_len]),
        )
        .await
        .map_err(|_timeout| ClientError::Io)?
        .map_err(|_| ClientError::Io)?;
        Ok(())
    }

    /// Read and decrypt the next inbound message.
    pub async fn receive(&mut self) -> Result<v2::Message<'_>, ClientError> {
        let mut len_buf = [0u8; 4];
        with_timeout(READ_TIMEOUT, self.connection.read_exact(&mut len_buf))
            .await
            .map_err(|_timeout| ClientError::Io)??;
        let length = u32::from_be_bytes(len_buf) as usize;

        if length > READ_BUFFER_LEN {
            return Err(ClientError::BufferOverflow);
        }

        with_timeout(
            READ_TIMEOUT,
            self.connection.read_exact(&mut self.read_buffer[..length]),
        )
        .await
        .map_err(|_timeout| ClientError::Io)??;

        let decrypted = self
            .crypto
            .decrypt(&mut self.read_buffer[..length])
            .map_err(|_| ClientError::Crypto)?;

        let message = decrypted.pread_with::<v2::Message<'_>>(0, ENDIAN)?;
        Ok(message)
    }
}
