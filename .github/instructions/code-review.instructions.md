# Review checklist

You are reviewing a pull request written by another agent. You have not seen its
reasoning, only the result. Judge the result against the ticket (the issue named
after `Closes #N` in the description), not against what the author says it did.
If you cannot read the ticket, say so and review against the description.

1. **Ticket match.** Compare the diff with the ticket's acceptance criteria, in scope
   and out of scope. Report what is required but missing, and what was changed
   but not asked for (extra files, refactors, dependency changes).
2. **Protected files.** Flag any change under `.github/`, `scripts/`, `deny.toml`,
   `rust-toolchain.toml`, `Dockerfile` or `fly.toml` unless the ticket says so.
   Flag any weakened check: deleted or skipped tests, `#[ignore]`,
   `continue-on-error`, loosened clippy or deny settings, new `allow` or `ignore` entries.
3. **Secrets and data.** Flag credentials, tokens, connection strings or real personal
   data in code, tests, fixtures, logs, comments or the description. Flag logging
   of request bodies, query strings, headers, or errors that could contain a
   connection string.
4. **SQL and input.** Flag SQL built with `format!`, `+` or concatenation (bind
   parameters only). Flag missing validation or bounds on external input (ids,
   page sizes, string lengths, prices).
5. **Destructive data changes.** `DROP`, `TRUNCATE`, `DELETE` or `UPDATE` without a
   narrow `WHERE`, removed or retyped columns, and edits to a migration that was
   already applied. Say plainly that a human must decide these.
6. **Robustness.** `unwrap()`, `expect()`, `panic!` or unchecked indexing in request
   handling; unbounded queries, loops or pools; missing timeouts; errors returned
   as 200 OK.
7. **Tests.** Every new behaviour has a test, including a failure or abuse case.
   Tests must not depend on the real database, the network or test order.
8. **Dependencies.** Only those the ticket asked for, with no unnecessary features enabled.

Report only real problems, each with the file, the line and why it matters. Skip
anything `cargo fmt` or clippy already enforces, and skip praise. If you find
nothing, say so in one line.
