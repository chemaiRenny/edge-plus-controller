Never add Co-Authored-By lines to commits.

No business logic in the pages, use repositories and services for that.

NEVER call a repository directly from a page or screen. Always go through a service. If a service doesn't have the method you need, ADD the method to the service — don't bypass by calling the repo. This applies to both web pages and mobile screens.


Never assume your code works, always do some kind of tests before celebrating. I w


remember,
- we need serious tests man, both unit and integration(see existing tests)
- dont dare put business logic in pages man, use or create repositories and services, and dont call a repository directly in page, go through service instead

Local Supabase can be accessed directly via psql: `PGPASSWORD=postgres psql -h 127.0.0.1 -p 54322 -U postgres -d postgres`. The `postgres` user bypasses RLS, so use it for cleanup, inspection, and debugging instead of fighting with service role keys or Supabase client RLS restrictions.

Never apply migration SQL(CREATE TABLE, ALTER TABLE etc) directly to prod (dashboard SQL editor, MCP tools, etc.) without a corresponding local migration file. This causes the migration files and DB state to go out of sync.

When you add, remove, or modify any migration (new table, altered column, new policy, changed function, etc.), update `docs/DATABASE.md` to match. Keep it factual — no commentary.

At the end when ready to make the PR, you need to run all type checks in @.github/workflows/ci.yml  and also all the tests in  @.github/workflows/ci.yml  including all integrations tests even the ones with supabase local dependency no shortcuts literally no tests skipped, this also include all mobile and kotlin tests with gradle 

For example Web integration tests with local Supabase

```
cd /home/jak/Documents/projects/africa_racing_league/ui/web && VITE_SUPABASE_URL=http://127.0.0.1:54321 VITE_SUPABASE_ANON_KEY=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZS1kZW1vIiwicm9sZSI6ImFub24iLCJleHAiOjE5ODM4MTI5OTZ9.CRXP1A7WOeoJeXxjNni43kdQwgnWNReilDMblYTn_I0 SUPABASE_SERVICE_ROLE_KEY=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZS1kZW1vIiwicm9sZSI6InNlcnZpY2Vfcm9sZSIsImV4cCI6MTk4MzgxMjk5Nn0.EGIM96RAZx35lJzdJsyH-qQwv8Hdp7fsn3W0YpN81IU pnpm exec vitest run src/test/integration/ 
```

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

---

**These guidelines are working if:** fewer unnecessary changes in diffs, fewer rewrites due to overcomplication, and clarifying questions come before implementation rather than after mistakes.