# guirs

Context for AI agents.

<!-- archeology-doc:begin context -->
## Agent context (archeology-doc)

This project is documented with **archeology-doc**. The knowledge lives in
`knowledge/` (Obsidian-compatible Markdown vault).

### When starting a session

1. Read `knowledge/00-overview.md`.
2. Read the stable memory: `knowledge/memory/facts.md`, `conventions.md`,
   `decisions.md` and `open-questions.md`.
3. Review the open findings in `knowledge/findings/` (`state: open`).
4. Before changing a zone of the code, run `adoc context <path> --format markdown`
   (or `--format json`): its notes, open findings, tests and dependencies in one call.

### When changing code

Keep the documentation up to date in the same session, without rebuilding the plan:

1. Before touching a zone, `adoc context <path>` (see above).
2. When the change is done, run `adoc sync`. What it does depends on whether
   the project uses versioned tracking (manifests in `archeology-doc.tracking/`):
   - Without tracking: it marks `status: stale` only the notes that cite the
     files you changed, reopens their tasks and creates `UPD-<module>` tasks
     for new code that no note cites.
   - With tracking: it does not mark `stale`; from the changes already
     committed in git it creates a batch of `UPD-<scope>-…` tasks, one per
     destination note. If the project has several scopes (e.g. `backend` and
     `frontend`), use `adoc sync --scope <scope>`.
3. For each note marked `stale`: fix what changed, update `sources` with
   `path:line` and `updated`, and set it back to `status: draft`.
4. For each `UPD-…` task: document the `# Read` files in the `# Produce` note
   (and add them to `sources`) or leave it for `adoc inspect`. In a batch task,
   also record the evidence that `# Verification` asks for.
5. Close each task you resolved with `adoc task done <id>` (it validates the note).
   Do not run `adoc plan --force` for a one-off change.

If the change alters behavior or configuration that can be documented:

- Destination: state which notes or documents must reflect it, or justify
  why none of them changes.
- Scope: with tracking, write only in your scope's `output_dir` (the manifest
  in `archeology-doc.tracking/` with the `project_id` of `archeology-doc.toml`;
  with several, the one covering the files you changed). Do not edit notes of
  other scopes: in a variant, the core's; in a component, another one's. A
  common note that applies only to some clients declares it in its frontmatter:
  `applies_to: [<scope>, …]`.
- Evidence: record the commit that introduces it (hash and change summary).
- Never approve (`adoc sync --approve`) or discard (`--discard`) a batch on the
  user's behalf: only the user decides.

### When ending a session

- Create `knowledge/memory/sessions/<YYYY-MM-DD>-<topic>.md` (temporary
  memory, template `_templates/session.md`) with what you learned.
- Only what is **verified in the code** goes into the stable memory, as an entry
  `- <YYYY-MM-DD> · <statement> · source: <path:line>`.

### Rules

- Cite every statement with `path:line`; if you cannot verify it, mark it
  `confidence: low`.
- The documented business rules are in `knowledge/features/` and
  `knowledge/modules/`.
- Never modify `openspec/specs/` directly; changes go in
  `openspec/changes/`. When you implement or archive a change, document the
  result in the vault (`openspec-docs` skill).
- Do not edit notes with `locked: true` or the content of the
  `<!-- archeology-doc:begin ... -->` regions: only archeology-doc regenerates them.
- Write the notes in English.
<!-- archeology-doc:end context -->

<!-- archeology-doc:begin project -->
## Project (archeology-doc inventory)

### Commands

- build: `cargo build --workspace`
- test: `cargo test --workspace`
- lint: `cargo clippy --workspace --all-targets -- -D warnings`
- format: `cargo fmt --all`

### Entry points

- `tests/integration/main.rs`

### Modules

- `src/ui` (50 files) — `knowledge/modules/src-ui.md`
- `src` (29 files) — `knowledge/modules/src.md`
- `tests/integration` (71 files) — `knowledge/modules/tests-integration.md`
- `examples` (15 files) — `knowledge/modules/examples.md`
- `src/context` (12 files) — `knowledge/modules/src-context.md`
- `src/app` (4 files) — `knowledge/modules/src-app.md`
- `src/platform/windows` (14 files) — `knowledge/modules/src-platform-windows.md`
- `src/platform` (10 files) — `knowledge/modules/src-platform.md`
- `src/platform/apple` (11 files) — `knowledge/modules/src-platform-apple.md`
- `src/platform/linux` (9 files) — `knowledge/modules/src-platform-linux.md`
- `tests` (4 files) — `knowledge/modules/tests.md`
- `src/ui/text_input` (1 files) — `knowledge/modules/src-ui-text_input.md`
- `src/layout` (1 files) — `knowledge/modules/src-layout.md`
- `src/element` (9 files) — `knowledge/modules/src-element.md`
- `android` (3 files) — `knowledge/modules/android.md`
- `src/wrap` (2 files) — `knowledge/modules/src-wrap.md`
- `src/ui/list` (1 files) — `knowledge/modules/src-ui-list.md`
- `src/ui/toast` (1 files) — `knowledge/modules/src-ui-toast.md`
- `src/rich` (1 files) — `knowledge/modules/src-rich.md`
- `src/clipboard` (1 files) — `knowledge/modules/src-clipboard.md`
- `src/inertia` (1 files) — `knowledge/modules/src-inertia.md`
- `src/ui/rich_text` (1 files) — `knowledge/modules/src-ui-rich_text.md`
- `src/platform/android` (1 files) — `knowledge/modules/src-platform-android.md`
- `src/edit` (1 files) — `knowledge/modules/src-edit.md`
- `src/input` (1 files) — `knowledge/modules/src-input.md`

### Sensitive areas

- Never read or quote secret files: `.env*`, `*.pem`, `*.key`, `credentials*`, `*.p12`, `*.pfx`, `*.jks`, `*.keystore`, `*id_rsa*`, `*id_ed25519*`, `*id_ecdsa*`, `.npmrc`, `.pypirc`, `.netrc`, `.git-credentials`, `*.tfvars`, `*.tfstate`, `secrets.*`, `*.secret`, `.aws/**`, `.docker/config.json`, `*.kdbx`.
<!-- archeology-doc:end project -->
