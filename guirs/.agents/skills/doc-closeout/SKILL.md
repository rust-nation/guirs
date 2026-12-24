---
name: doc-closeout
description: Brings the vault documentation up to date after a code change and checks that it is consistent. Use it when finishing a change, before a commit or a PR, or when adoc sync reports stale notes or UPD tasks.
---

# doc-closeout

<!-- archeology-doc:begin skill -->
1. Run `adoc sync` (if the project has several scopes, `adoc sync --scope <scope>`) and read what it reports.
2. For each note marked `status: stale`, fix what changed, update `sources` with `path:line` and `updated`, and set it back to `status: draft`.
3. For each `UPD-…` task, document the `# Read` files in the `# Produce` note and add them to `sources`. If the task belongs to a tracking batch, also record the evidence that `# Verification` asks for.
4. Close each resolved task with `adoc task done <id>`, which validates the note.
5. Run `adoc check` and fix what it reports.
6. Summarize the result as PASS or PENDING, with the updated notes, the closed tasks, the ones still open and what you could not verify. A step you could not run counts as unverified, not as passed.

Rules:

- Do not run `adoc plan --force` for a one-off change.
- If the project uses versioned tracking (`archeology-doc.tracking/`), write only in your scope's `output_dir` and do not edit notes of other scopes.
- Never approve (`adoc sync --approve`) or discard (`--discard`) a batch: only the user decides.
- Do not edit notes with `locked: true` or the `<!-- archeology-doc:begin ... -->` regions.
<!-- archeology-doc:end skill -->
