---
name: change-impact
description: Analyzes the impact of a change before making it and, when done, compares the plan with the actual diff. Use it before a change that crosses modules or touches public interfaces, data, migrations, authentication or configuration, and when closing it.
---

# change-impact

<!-- archeology-doc:begin skill -->
Stay read-only until the user approves the change. Prove each dependency with evidence (imports, calls, routes, schemas, configuration, `git grep`); do not infer it from a folder name. Mark what you cannot check as "unverified".

Before the change:

1. For each area you will touch, run `adoc context <path>` (or `--format json`). It gives you its notes, open findings, tests and dependencies.
2. Answer in this order:
   - Code: affected entry points, direct callers, consumers and generated code.
   - Data: schemas, migrations, serialization, caches or historical data that change.
   - Interfaces: APIs, messages, file formats or CLI commands that change, and who consumes them.
   - Tests: which tests must prove the change and which are missing (see the reports in `knowledge/tests/`).
   - Documentation: which notes in `knowledge/` cite the affected files, and which open findings in `knowledge/findings/` the change touches.
   - Release: order, compatibility window, rollback and irreversible effects. For migrations, breaking changes or authentication, a missing rollback plan is a blocker: say so.
3. If the change is small, report the analysis in your answer. Do not create a new document unless the user asks for it.

After the change:

4. Compare `git diff` with the plan. Check whether it solves the original problem, whether it went beyond its scope, and whether temporary code, half-done migrations or pending tasks remain.
5. If the change involves a hard-to-reverse decision, record it in `knowledge/memory/decisions.md` with its source.
6. Finish with the `doc-closeout` skill.
<!-- archeology-doc:end skill -->
