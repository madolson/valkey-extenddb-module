# How an ExtendDB backend RFC gets accepted

Scope: what a Valkey storage backend RFC (`valkey-extenddb-storage`) must contain and who must approve it. Sources are the ExtendDB checkout pinned at `2ef56139ef68b1210e67130726e32e550005635f` (cited `extenddb@2ef5613:path:line`) and the ExtendDB/extenddb GitHub PRs, read on 2026-11-20.

The per-criterion RFC-0003 table lives in a separate doc. This one covers process, approvers, policy, traits, and what reviewers have actually asked for.

## 0. Does a third-party backend need an RFC at all?

Not strictly. The written rules only bind in-tree backends.

- An RFC is required for changes that touch "The `Storage` trait or any storage backend contract" (`extenddb@2ef5613:docs/rfcs/README.md:12`). A crate that implements the trait outside the repo changes nothing in the repo.
- RFC-0002 says the ExtendDB organization "Does **not** endorse or guarantee compatibility of third-party backends", "Does **not** provide support", and "**May** link to third-party backends in a community-maintained list" (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:262-265`).
- The reference binary is written for out-of-tree use: "A third-party backend author copies this file, swaps the `backend()` call for their crate, and ships their own `extenddb-<backend>` image, with no edits to any ExtendDB core crate" (`extenddb@2ef5613:crates/bin/src/main.rs:6-10`, paraphrasing the em dash).

An RFC becomes required when the Valkey work needs any of: an in-tree crate, a support tier row in the README, a listing, or any change to `crates/storage` (new `StorageError` variant, new trait method, new config hook). Every backend so far needed at least one shared change (see section 5.10). Plan for an RFC.

## 1. Lifecycle

### Written process

| Stage | Rule | Source |
|---|---|---|
| Draft | Copy `0000-template.md` to `docs/rfcs/0000-my-proposal.md`. Keep `0000` until accepted. Open a PR; the PR is the discussion thread. A maintainer may move broad debate to GitHub Discussions. | `extenddb@2ef5613:docs/rfcs/README.md:28-32` |
| Under Review | A maintainer assigns reviewers from CODEOWNERS: "at minimum two maintainers, including at least one code owner for each surface the RFC affects." Discussion inline on the PR. | `extenddb@2ef5613:docs/rfcs/README.md:33-36` |
| Final Comment Period | When reviewers align, a maintainer announces a 7-day FCP in the PR and sets `FCP ends:` in the file. Accepted at FCP end if "at least two maintainers have approved, no maintainer has requested changes, and no new substantive objections were raised during the FCP." A new substantive objection resets the clock by 7 days. | `extenddb@2ef5613:docs/rfcs/README.md:37-42`, template `extenddb@2ef5613:docs/rfcs/0000-template.md:6` ("minimum 7 days") |
| Accepted | PR merged with "a real number assigned by the maintainer (next unused `NNNN`)". Implementation PRs reference the RFC by number. | `extenddb@2ef5613:docs/rfcs/README.md:43-44` |
| Rejected / Withdrawn | Still merged into `docs/rfcs/` with `Status: Rejected` or `Status: Withdrawn`. | `extenddb@2ef5613:docs/rfcs/README.md:45-46` |

Statuses allowed in the header: `Draft | Under Review | Final Comment Period | Accepted | Rejected | Withdrawn` (`extenddb@2ef5613:docs/rfcs/0000-template.md:3`). Required header fields: Status, Author, Created, FCP ends, Tracking issue (`extenddb@2ef5613:docs/rfcs/0000-template.md:3-7`). Required sections: Summary, Motivation, Detailed design (including "New operational requirements" and an implementation sketch), Drawbacks, Alternatives, Unresolved questions, Prior art (`extenddb@2ef5613:docs/rfcs/0000-template.md:9-47`).

CONTRIBUTING adds: open or find an issue first, link the RFC PR to it, "Allow time for the RFC to be reviewed, discussed and voted on", and a new storage backend "must also satisfy the Backend Acceptance Criteria" (`extenddb@2ef5613:CONTRIBUTING.md:23-29`). RFC-0002 adds an external-contributor path: open an issue with use cases, links, and a maintenance commitment; maintainers judge fit and sustainability (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:220-222`).

Durations: the only fixed duration is the 7-day FCP and its 7-day reset. There is no SLA for review.

Who decides: maintainers. "Maintainer" means the people in `.github/CODEOWNERS`, per the author of the process in [#96](https://github.com/ExtendDB/extenddb/pull/96#discussion_r3291686971): "we are treating the people listed in `.github/CODEOWNERS` as the maintainer set". Issue [#117](https://github.com/ExtendDB/extenddb/issues/117) proposed `MAINTAINERS.md` and `GOVERNANCE.md`. It was closed as completed on 2026-10-14, but neither file exists at the pinned SHA.

### What actually happened

None of the backend RFCs went through FCP. No PR or issue in the repo uses the phrase "Final Comment Period" outside the template text (GitHub search, 2026-11-20).

| PR | What | Opened, merged | Approvals | Merged by | File status at pinned SHA |
|---|---|---|---|---|---|
| [#96](https://github.com/ExtendDB/extenddb/pull/96) | RFC process, CODEOWNERS | 05-21, 05-26 | review comments from `jcshepherd` | `demohan` | n/a |
| [#176](https://github.com/ExtendDB/extenddb/pull/176) | RFC-0002 | 06-22, 06-26 | `yesyayen` (not in CODEOWNERS) | `jcshepherd` (author) | `Status: Draft` (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:3`) |
| [#207](https://github.com/ExtendDB/extenddb/pull/207) | MongoDB RFC plus the full implementation (46 files) | 07-08, 08-11 | `LeeroyHannigan` | `LeeroyHannigan` | File still `0000-mongodb-backend.md`, titled "RFC-206", `Status: Draft` (`extenddb@2ef5613:docs/rfcs/0000-mongodb-backend.md:1-3`). Not in the README index. |
| [#214](https://github.com/ExtendDB/extenddb/pull/214) | RFC-0003 | 07-15, 10-23 | `jcshepherd` | `jcshepherd` | `Status: Draft` (`extenddb@2ef5613:docs/rfcs/0003-backend-acceptance-criteria.md:3`) |
| [#338](https://github.com/ExtendDB/extenddb/pull/338) | Cassandra RFC plus implementation | 09-10, 10-13 | `robinnsc`. `LeeroyHannigan`'s changes-requested review was dismissed. | `jcshepherd` (author) | `draft-cassandra-backend.md`, titled "RFC-000X", `Status: Draft` (`extenddb@2ef5613:docs/rfcs/draft-cassandra-backend.md:1-3`) |
| [#186](https://github.com/ExtendDB/extenddb/pull/186) | Bigtable RFC | 06-29, open | changes requested 11-19 | | labeled `accepted` |
| [#142](https://github.com/ExtendDB/extenddb/pull/142) | TiDB RFC | 05-28, open | none | | labeled `accepted` |
| [#1184](https://github.com/ExtendDB/extenddb/pull/1184) | Couchbase RFC | 11-19, open | none, no comments | | |

The README index lists 0001 (empty), 0002, and 0003, all as Draft (`extenddb@2ef5613:docs/rfcs/README.md:52-56`).

The real gate is one maintainer, `LeeroyHannigan`, who reviews the RFC against a running implementation. On #186 he said so himself: "I put the `accepted` label on with my 7 July 'accepted in principle' comment, but the process in `docs/rfcs/README.md` hasn't run yet. There are no maintainer reviews and no final comment period, the file still says `Status: Draft`, and it has no number" ([#186 review](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582)). His process asks on #186:

- Keep the RFC only in the RFC PR. The implementation PR "references the RFC by number once this one merges" ([#186 review](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582), [#1154 item 45](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)).
- "keep the title at RFC-0000 until a number is assigned at acceptance, since 0003 is already referenced in shipped code" ([#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5451776393)).

Takeaway for Valkey: follow the written process to the letter (0000 file name, issue first, two CODEOWNER approvals, explicit FCP request), and expect the substantive review to be a live run of the implementation by `LeeroyHannigan`.

## 2. Who must approve

`.github/CODEOWNERS` gives every path the same ten owners: `amrith`, `c33howard`, `jcshepherd`, `pdf-amzn`, `LeeroyHannigan`, `robinnsc`, `eliseong`, `hitesh96db`, `Navareamol`, `demohan` (`extenddb@2ef5613:.github/CODEOWNERS:11-32`). The last matching pattern wins (`:4`). Enforcement depends on a branch protection setting that the file only describes (`:7-8`). Nobody can confirm it is on from the repo contents.

| Surface a Valkey RFC or crate touches | CODEOWNERS line | Owners |
|---|---|---|
| `docs/rfcs/0000-valkey-backend.md` | `docs/rfcs/` (`:30`) | the ten |
| `crates/storage/` (any `StorageError`, trait, or config change) | `crates/storage/` (`:18`) | the ten |
| `crates/engine/` (any shared engine change) | `crates/engine/` (`:20`) | the ten |
| `crates/bin/` (a `valkey` feature, if in-tree) | `crates/bin/` (`:26`) | the ten |
| `.github/workflows/integration-valkey.yml` | `.github/` (`:32`) | the ten |
| `crates/storage-valkey/`, `devtools/`, `tests/`, `docs/manuals/`, `README.md` tier row | no specific entry. In-tree backend crates other than `storage-postgres` have none (`crates/storage-mongodb`, `-cassandra`, `-sqlite` fall through to `*` at `:11`). | the ten |
| A crate in a separate repo | not covered | ExtendDB has no say beyond listing |

So the "one code owner per surface" rule reduces to "two of these ten". RFC-0002 promises an approved external contributor "directory-level write access via GitHub CODEOWNERS" (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:222`). No backend has such an entry, including MongoDB, whose RFC says it "is maintained by the MongoDB team" (`extenddb@2ef5613:docs/rfcs/0000-mongodb-backend.md:10`).

Observed reviewers on backend work: `LeeroyHannigan` (every backend RFC and implementation), `jcshepherd` (RFC-0002 author, Cassandra author), `robinnsc` (approved Cassandra, backup work), `amrith` (CI comments on #338), `navareamol` (triage acknowledgements on #142 and issue #206).

## 3. RFC-0002 and RFC-0003

### RFC-0002: Backend Plugin Policy

Status Draft, author `jcshepherd` (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:3-4`).

In-tree vs third-party:
- In-tree: all officially supported backends live in the mono-repo under `crates/storage-{backend}/`, selected by Cargo feature (`:31-46`). Multi-repo was rejected for overhead (`:281-298`).
- Third-party: anyone may build one. No endorsement, no support, optional listing (`:262-265`).

Naming: third-party crates "should use distinct package names prefixed with the name of the backend itself (e.g., `mongodb-extenddb-storage` when published by a third party" (`:267`). `valkey-extenddb-storage` complies.

Support tiers: RFC-0002 defines none. Tiers live in the README: Stable, Beta, Experimental (`extenddb@2ef5613:README.md:49-53`). A backend moves up one tier per minor release, after maintainers agree in an issue that CI has been reliably green and the known limits fit (`:55`). The table has one row per backend with tier, topology, upgrade story, API coverage, CI job, and known limits (`:57-62`). MongoDB is Beta, Cassandra Experimental. The versioning policy does not cover experimental backends (`extenddb@2ef5613:docs/versioning.md:49`). That tier system is for in-tree backends. A third-party crate gets no row.

Conformance model (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:54-66`):
1. Mandatory traits: implement and pass 100% of their conformance tests.
2. Optional traits: skip them or stub them to `Unimplemented`. If implemented, pass 100%.
3. All or nothing per trait. No partial support.
4. Match DynamoDB on errors, pagination, isolation, atomicity, and consistency. RFC-0003 lists the invariants.
5. The README says which optional traits are implemented. Per-trait pass rates are published and tracked in CI.

What every backend must publish:
- A compatibility matrix in the backend README, updated each release (`:70-78`).
- Explicit errors for unsupported features: `OperationNotSupported`, `ValidationException`, or documented degradation. "Backends MUST NOT silently ignore unsupported features or return partial/incorrect data" (`:80-85`).
- Extensions must not change DynamoDB semantics or performance predictability. Joins, automatic GSI selection, and cross-table transactions are prohibited. Separate-API full-text search and opt-in read-your-writes are acceptable (`:101-120`).

External contributor acceptance criteria (`:226-231`): RFC-0003 invariants, conformance for required and implemented traits, a setup guide, architecture notes, troubleshooting, integration tests in CI, maintainer approval. Ongoing duties: respond to issues, update dependencies, adapt to trait changes, support new DynamoDB features (`:233-239`).

Architectural discipline: the binary builds with no backend feature, and backend crates depend only on `storage` and common utilities, not on each other (`:243-252`).

Release model: crates.io with semver, and "Breaking changes to `extenddb-storage` trigger coordinated releases" (`:258`). The versioning policy excludes the crate APIs: "the `Storage` trait among them ... published to crates.io, to build ExtendDB from them, not as a library interface, and the trait still changes" (`extenddb@2ef5613:docs/versioning.md:46`). For an out-of-tree crate this is the biggest risk. See open question 4 in section 6.

### RFC-0003: Backend Acceptance Criteria

Status Draft, author `LeeroyHannigan` (`extenddb@2ef5613:docs/rfcs/0003-backend-acceptance-criteria.md:3-4`). It was "distilled from the review of several backend RFCs" (`:12`), meaning the MongoDB review in #207. Every criterion has a #207 finding behind it (section 5).

Structure: ten sections, 38 numbered criteria.

| § | Topic | Criteria | Lines |
|---|---|---|---|
| 1 | Item identity | 1.1 to 1.4 (collision-free keys, delimiters, 38-digit numbers, binary order) | `:28-39` |
| 2 | Secondary indexes | 2.1 to 2.7 | `:41-55` |
| 3 | Transactions | 3.1 to 3.5 | `:57-67` |
| 4 | Concurrency and isolation | 4.1 to 4.5 | `:69-79` |
| 5 | Streams | 5.1 to 5.6 | `:81-93` |
| 6 | Condition expressions, plus two code and doc standards | 6.1 to 6.3 | `:95-106` |
| 7 | Query and Scan | 7.1 to 7.4 | `:108-116` |
| 8 | Multi-tenancy | 8.1 to 8.2 | `:118-122` |
| 9 | Error fidelity | 9.1 to 9.2 | `:124-128` |
| 10 | Operational correctness | 10.1 to 10.3 | `:130-136` |

Gating rules:
- Required test suites, 100% pass against the backend, with Python and Rust both mandatory: `devtools/run-tests --extenddb --rust`, `--rust-integration`, `--pytest`, `--comprehensive`, and `--external` "where applicable". Together they are `--all`, "which must pass in CI before acceptance" (`:140-148`). The flags exist (`extenddb@2ef5613:devtools/run-tests:141-146`), and `--backend NAME` picks the server backend (`:111`). Bigtable's author found `--backend` must be extended per backend ([#1154](https://github.com/ExtendDB/extenddb/pull/1154#issuecomment-7015780350)).
- Recommended stress tests under concurrency, seven scenarios (`:150-160`). Reviewers run these themselves.
- No benchmark requirement. RFC-0003 never mentions throughput or latency. Performance enters through RFC-0002's ban on unpredictable extensions (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:108`) and through reviewer asks (section 5.9).
- No durability criterion. Nothing in RFC-0003 says an acknowledged write must survive a crash. For Valkey this gap matters most. Expect a reviewer to raise it.
- No Unresolved questions section.

## 4. Mandatory vs optional traits

RFC-0002's classification (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:124-151`) does not match the code. The code decides: a backend's factory must return `ServerComponents` with `Arc<dyn StorageEngine>`, `Arc<dyn CatalogStore>`, and `Arc<dyn CredentialStore>` (`extenddb@2ef5613:crates/storage/src/server_components.rs:29-43`). The supertraits are blanket-implemented only for types that implement every bound (`extenddb@2ef5613:crates/storage/src/lib.rs:760-774`). Nearly everything RFC-0002 calls optional is required at compile time. "Optional" means implementing the trait with methods that return `StorageError::Unsupported`, which "reports a capability the backend never claimed" and maps to ValidationException rather than 500 (`extenddb@2ef5613:crates/storage/src/error.rs:94-98`, [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5451776393)).

| Trait | Defined | RFC-0002 says | Code requires | Notes |
|---|---|---|---|---|
| `TableEngine` | `extenddb@2ef5613:crates/storage/src/lib.rs:224` | mandatory | yes, `StorageEngine` bound `:746` | |
| `DataEngine` | `:301` | mandatory | yes, `:747` | Includes `transact_get_items` `:481` and `transact_write_items` `:509`. RFC-0002 calls Transactions optional (`0002:58`), but the methods live in a mandatory trait. `yesyayen` flagged this in [#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3461475768), and it was not fixed. |
| `VectorSearchEngine` | `:534` | not listed | no | The only truly optional trait. Exposed via `DataEngine::as_vector_search`, which defaults to `None` (`:469-471`). The engine rejects vector requests while it returns `None`. |
| `MetadataEngine` (TTL, tags, sizes) | `:544` | optional | yes, `:748` | |
| `StreamEngine` | `:633` | optional | yes, `:749` | `sequence_number_width` defaults to 21 (`:698-704`) |
| `BackupCatalog` | `extenddb@2ef5613:crates/storage/src/backup_catalog.rs:1039` | (as `BackupEngine`) optional | yes, `lib.rs:750` | |
| `LegacyBackupReader` | `backup_catalog.rs:1760` | not listed | yes, `lib.rs:751` | |
| `RestoreEngine` | `extenddb@2ef5613:crates/storage/src/restore_engine.rs:75` | not listed | yes, `lib.rs:752` | |
| `SnapshotEngine` | `extenddb@2ef5613:crates/storage/src/snapshot.rs:522` | not listed | yes, `lib.rs:753` | |
| `WorkerStore` | `lib.rs:731` | optional | yes, `lib.rs:754` | |
| `StorageEngine` | `lib.rs:745` | n/a | the supertrait | no methods of its own |
| `ManagementStore` | `extenddb@2ef5613:crates/storage/src/management_store/mod.rs:222` | mandatory | yes, `CatalogStore` bound `lib.rs:781` | |
| `AdminStore` | `management_store/mod.rs:163` | mandatory | yes, `lib.rs:782` | |
| `PasswordHashStore` | `management_store/mod.rs:202` | not listed | yes, `lib.rs:783` | Missing from RFC-0002 and from manual 12's trait list |
| `SettingsStore` | `management_store/mod.rs:56` | optional | yes, `lib.rs:784` | |
| `MetricsStore` | `management_store/mod.rs:112` | optional | yes, `lib.rs:785` | |
| `RateLimitStore` | `management_store/mod.rs:135` | optional | yes, `lib.rs:786` | |
| `AuthorizationStore` | `extenddb@2ef5613:crates/storage/src/authorization_store.rs:20` | mandatory | yes, `lib.rs:787` | |
| `CatalogStore` | `lib.rs:780` | n/a | the supertrait | `secret_keys` defaults to `None` (`:797`), but "every backend that serves returns its key holder" |
| `CredentialStore` | `extenddb@2ef5613:crates/auth/src/lib.rs:92` | not listed | yes, `server_components.rs:39` | `yesyayen` flagged this in [#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3461572922). `jcshepherd` replied "I think 'intentional' would be an overstatement" ([#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3484048307)). Still missing. |
| `Bootstrapper` | `extenddb@2ef5613:crates/storage/src/bootstrapper.rs:49` | mandatory | yes, via `Backend.bootstrapper` | |
| `ServerRuntimeHooks` | `extenddb@2ef5613:crates/storage/src/hooks.rs:47` | not listed | `Option` in `ServerComponents` (`server_components.rs:42`) | Required in practice: RFC-0003 10.1 says stream and TTL workers must be spawned via `spawn_workers` (`hooks.rs:64`) |

The `Backend` struct (`extenddb@2ef5613:crates/storage/src/backend.rs:41-63`) also requires a name, bootstrapper factory, config deserializer, `OperationsEngine`, settings store factory, management store factory, diagnostics store factory, server components factory, and `CatalogMigrations`. It is installed once with `set_backend` (`:87-89`).

Manual 12 is stale and should not be the RFC's reference:
- It says "13 storage traits" and lists `BackupEngine` (`extenddb@2ef5613:docs/manuals/12-extending-extenddb-storage.md:29`, `:45`, `:240`, `:454`). `grep -rn 'trait BackupEngine' crates` finds nothing. It was split into the four backup traits above.
- It says registration uses `inventory::submit!` (`:51`, `:341-364`, `:464`). `backend.rs` says the `inventory` model was replaced (`extenddb@2ef5613:crates/storage/src/backend.rs:16-23`).
- It omits `PasswordHashStore`. It does still give the design constraints a Valkey RFC must address: transaction isolation (`:375-382`), atomic stream capture (`:384-386`), no in-process caching without cross-instance invalidation and "explicit human approval" (`:388-390`), sequence monotonicity (`:392-394`), and CASCADE semantics (`:396` onward). Its test guidance is "If your backend passes the same tests, it is correct" (`:371`).

## 5. What reviewers asked for

Sources: MongoDB [#207](https://github.com/ExtendDB/extenddb/pull/207) (four review passes by `LeeroyHannigan`), Cassandra [#338](https://github.com/ExtendDB/extenddb/pull/338) (`LeeroyHannigan` review plus 12 inline comments, and `amrith`), Bigtable RFC [#186](https://github.com/ExtendDB/extenddb/pull/186) and implementation [#1154](https://github.com/ExtendDB/extenddb/pull/1154), TiDB [#142](https://github.com/ExtendDB/extenddb/pull/142), and policy PRs [#176](https://github.com/ExtendDB/extenddb/pull/176), [#214](https://github.com/ExtendDB/extenddb/pull/214), and [#96](https://github.com/ExtendDB/extenddb/pull/96).

Not found:
- The Cassandra RFC got no review of its own. It arrived inside the implementation PR #338, and every comment there is on code.
- `LeeroyHannigan` wrote that "the full analysis with the probes, the should-fix list, and a proposed acceptance path comes separately" ([#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)). #338 has no issue comments, and a search for "acceptance path" finds nothing.
- Couchbase #1184 and its issue #1183 have no comments.
- Closed RFC [#168](https://github.com/ExtendDB/extenddb/pull/168) ("serve orchestration extraction for external backends") has no comments.

All quotes are verbatim. Long quotes are trimmed with "...".

### 5.1 Method: reviewers run the code, not just read the RFC

- "I rebuilt from `d9fe4da` and re-ran everything against MongoDB 7 ... Every number below came out of a log file with a captured exit code." `LeeroyHannigan`, [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)
- "111 differential write probes and every read probe matched the postgres backend exactly" `LeeroyHannigan`, [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)
- "I ran 1,388 wire tests from 58 of our pytest files against a Bigtable server and a SQLite server ... 139 fail on Bigtable and pass on SQLite." `LeeroyHannigan`, [#1154](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "So a green run here is evidence of a lucky schedule rather than of correctness" `LeeroyHannigan`, [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)

Expect differential testing against PostgreSQL or SQLite, races measured as "N of M trials", and load-dependent bugs.

### 5.2 Docs must describe the system as built (RFC-0003 6.2, 6.3)

- "The RFC's headline claim ... does not describe the implementation as built." The finding was a condition-pushdown compiler that was dead code, hidden by `#![allow(unused)]`. `LeeroyHannigan`, [#207 M6](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "RFC-0003 §6.3 asks an RFC not to present a mechanism as working unless it is in the live code path. Parts of the new text don't match the code" `LeeroyHannigan`, [#186](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582)
- "The summary calls the backend production-grade ... Please state the tier as Experimental." Same review.
- "The RFC shouldn't claim these as solved until the code solves them." Same review.
- "Testing Strategy 3 names TLC model checking, but no TLA+ spec or config is in the tree." Same review.
- "`differences-from-dynamodb.md` isn't updated" `LeeroyHannigan`, [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589)
- "No document describes the backend: no README tier row, crate README, setup guide or row in `docs/differences-from-dynamodb.md`." `LeeroyHannigan`, [#1154 item 20](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "I wonder if we need to have a tenet or a 'litmus test' ... 'Any application that runs on ExtendDB will run on DynamoDB with no unexpected behavioral changes other than per-call latency differences.'" `jcshepherd`, [#214](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590849870)

### 5.3 Key identity and ordering (RFC-0003 1.x, 7.4)

- "item A `{pk:"a#b", sk:"c"}` and item B `{pk:"a", sk:"b#c"}` both produce `_id = "a#b#c"`." `LeeroyHannigan`, [#207 C9](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "DynamoDB: 38 significant digits, all values distinct. Decimal128 holds 34" [#207 C10](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036). MongoDB shipped by rejecting 35 to 38 digits, which reviewers listed as non-blocking: "Postgres accepts them, same key, different answer per backend" ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589)).
- "MongoDB compares BinData by length first ... DynamoDB orders binary by unsigned lexicographic byte order." [#207 M5](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "numeric keys need an order-preserving byte encoding, and numbers must round-trip as exact decimals (not floats). This currently only shows up under Testing but it's a core design detail" `LeeroyHannigan`, [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379)
- "The generated index-key columns must use a binary collation ... and a decimal type for numeric keys" `LeeroyHannigan`, [#142](https://github.com/ExtendDB/extenddb/pull/142#issuecomment-4904644907)
- "Raw-to-end-of-key is only safe for the *terminal* segment" (GSI composite key inversion) `LeeroyHannigan`, [#186 B3](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5371285830)
- "A base-table Query uses an S or B sort-key bound as a prefix ... please add the five-item case to the emulator suite." [#1154 item 4](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "A GSI shadow row key can exceed Bigtable's 4,096-byte limit with valid keys" [#1154 item 5](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Does the ExtendDB front-end reject values outside the DynamoDB numeric range?" `jcshepherd`, [#214](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590856738) (no reply on the PR)

### 5.4 Concurrency and atomicity (RFC-0003 4.x)

- "every Mongo error maps to `StorageError::Internal` ... Under sustained contention the backend sprays 500s where DynamoDB and the PostgreSQL backend absorb the contention silently." [#207 C3](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "an `ADD requests :one` rate-limiter at ~50 concurrent updates/sec on one key returns a stream of 500s" [#207 M2](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "Conditional PutItem is not atomic. ... both succeeded in 30 of 30 trials, postgres 0 of 60. Needs the OCC treatment UpdateItem has" `LeeroyHannigan`, [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006876998)
- "Same request, two spellings, different atomicity" (alias `#p` vs `pk`) [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877004)
- "Every write path needs to advance or clear `version` under the same protocol." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877010)
- "both calls succeeded in 30 of 30 trials and the item was gone in 16 of 30, which no serial order allows." (conditional DeleteItem) [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877019)
- "The defects are concentrated in the write paths that depend on what they read." [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)
- "Conditional/transactional writes: must stay atomic (no write-skew)" [#142](https://github.com/ExtendDB/extenddb/pull/142#issuecomment-4904644907)

### 5.5 Transactions and idempotency (RFC-0003 3.x)

- "TransactWriteItems drops stream records and GSI updates entirely" [#207 C2](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "Idempotency tokens are not account-scoped ... cross-account ClientRequestToken collision" [#207 C11](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "No unique index on idempotency token -> duplicate ClientRequestToken can execute twice" [#207 M4](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "The token is reserved durably ... before the ledger entry exists, and nothing deletes it when the transaction is cancelled. ... Reserve it inside the ledger commit, or release it on every cancellation path." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877022)
- "`TransactWriteItems` needs `ClientRequestToken` idempotency (10-minute window) and must reject two operations on the same item" [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379)
- "`TransactGetItems` serializable guarantee is asserted but the mechanism is missing. ... Either specify the mechanism ... or downgrade the claimed guarantee." [#186 B2](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486)
- "It never states *when success is returned to the client*. ... State the ack point explicitly." [#186 N1](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486)
- "An error after the commit point reaches the client ... the retry applies the write a second time. So `ADD #n :one` adds two." [#1154 item 9](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "conformant backend should also match DynamoDB's isolation level (along with Atomicity and Consistency)" `yesyayen`, [#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3461475444)
- "I think transactions should be optional: not all backends can provide DynamoDB's isolation" `yesyayen`, [#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3461475768)

### 5.6 Read consistency (RFC-0003 4.5, 2.7)

- "a row's new value must not be visible until the transaction's commit point ... which is a dirty read and breaks read-committed" [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379)
- "A user-supplied connection string containing `readPreference=secondaryPreferred` would silently break `ConsistentRead=true`" [#207 m3](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036), and "The connection-string guards only cover one of five clients." [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)
- Stricter-than-DynamoDB GSI consistency is acceptable if documented: "please document it as an intentional backend difference, and still reject ConsistentRead=true on a GSI" [#142](https://github.com/ExtendDB/extenddb/pull/142#issuecomment-4904644907)
- "After a node stop between the commit point and the end of `roll_forward`, GetItem returns the old value." [#1154 item 40](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)

### 5.7 Secondary indexes (RFC-0003 2.x, 10.2)

- "GSI index collection uses GSI keys as document `_id`, silent data loss on duplicate index keys" [#207 C1](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "UpdateTable GSI creation performs no backfill (and reports ACTIVE immediately)" [#207 C5](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "`UpdateItem SET status = :done` on a `status`-keyed GSI -> the item remains indexed under `pending` and `done` forever." [#207 C6](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "gsi_cache incoherent across processes, indexes silently never maintained" [#207 M8](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "Write CREATING, fence writers until the table exists, backfill asynchronously, and reach ACTIVE only when the backfill commits." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877030)
- "A failed write to a GSI shadow table is only logged, and the write succeeds" [#1154 item 7](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "A new GSI can go ACTIVE without some writes ... Please close the window before the index goes ACTIVE." [#1154 item 13](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "A GSI with more than one HASH or RANGE attribute keys its rows on the first of each ... If that's out of scope, refuse the extra conditions" [#1154 item 2](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)

### 5.8 Streams and TTL (RFC-0003 5.x, 10.1)

- "Sequence numbers assigned outside the transaction -> gap-read: stream records permanently skipped" [#207 C4](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "Shard IDs collide across accounts and table re-creations, cross-tenant stream record leakage (SECURITY)" [#207 C7](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "UpdateItem that creates an item emits MODIFY with a fabricated OldImage instead of INSERT" [#207 C8](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "24-hour stream retention never enforced, cleanup worker never spawned" [#207 M11](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "UpdateTable stream enable is not idempotent, duplicate shards and broken stream ARNs" [#207 M12](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036)
- "`instance_id` is always None here, so every node falls back to 'default' and derives the same HLC node id" [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877041)
- "sequence number assignment and record visibility must be commit-ordered with the base table write." `jcshepherd`, [#214](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590910786)
- "relying on native TiDB TTL means expired items won't emit `REMOVE` stream records, that's a breaking gap, not just a caveat." [#142](https://github.com/ExtendDB/extenddb/pull/142#issuecomment-4904644907). Same ask for Bigtable in [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379).
- "TTL never deletes an item written before TTL was enabled. ... Please index the existing items when TTL is enabled, and report ENABLING until that scan ends" [#1154 item 8](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Single-item stream emission is unfenced. ... a crash between them loses the stream record." [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5451776393)

### 5.9 Performance, scaling, and benchmarks

No reviewer has asked for a formal benchmark, and RFC-0003 has none. Performance shows up three ways.

- As acceptance evidence: "throughput at 32 clients is within roughly 10 percent of postgres on writes." [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)
- As load-dependent correctness: "Under a busy mongo, a 40,000-item restore reports ACTIVE with **0 items readable, 10 out of 10 consecutive runs**" [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298). On #338, a GSI build "With one concurrent writer on a 10,000 item table" ended with "35 of 10,200" items in the index ([#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877030)).
- As "reads that grow with the data" ([#1154 items 22-25](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)):
  - "At 50 writes per second to one shard, the shard holds about 4.3 million records after 24 hours, and each GetRecords reads all of them." (item 23)
  - "one 1 MB page of 100-byte items over a partition of 1,000,000 items reads about 9,000,000 rows" (item 22)
  - "A table of 100 million items with 3 GSIs means about 600 million row reads per pass." (item 25)
- Load-induced faults: "Under load on the emulator, the gRPC client drops its connection ... `test_concurrency.py::TestParallelInserts::test_parallel_inserts` failed in 3 of 3 runs" [#1154 item 19](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)

Precedent in RFC text: MongoDB has a "Performance characteristics" section, prose only (`extenddb@2ef5613:docs/rfcs/0000-mongodb-backend.md:252-264`), and a "Target scale" of "~500 DynamoDB tables" (`:205`). Cassandra states TTL throughput as "up to 100 items per table per 60-second cycle" (`extenddb@2ef5613:docs/rfcs/draft-cassandra-backend.md:187-189`). The README tier table lists TTL throughput as a known limit for each backend (`extenddb@2ef5613:README.md:59`, `:62`).

### 5.10 Shared code changes go in their own PR

- "This changes shared engine behavior and breaks AT_SEQUENCE_NUMBER on postgres, sqlite, and mongodb. ... This belongs in its own PR with regression tests for unpadded input on every backend." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877033)
- "Added to the shared trait for one backend's need and never called" [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877052)
- "The shared `StorageError` enum gained a `TransactionConflict` variant, additive and reasonable, but it's a shared type, so flag it for an owner decision." [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589)
- "The crate repeats a check and helpers that already exist. ... Please delete both copies" [#1154 item 26](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436), and item 46 for more copies.

### 5.11 CI and testing

- "Nothing in CI exercises this backend. ... the backend has compile-only coverage in CI" [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)
- "No mongo-specific Rust integration tests." Same comment.
- "No workflow in this PR runs anything against Cassandra ... RFC-0002 requires conformance results tracked in CI, and this backend implements every trait, so that obligation is total." [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)
- "Hardcoded contact point with no environment override and no skip gate, so the 25 tests in this crate's integration files fail `cargo test --workspace`" [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877072)
- "This test prints and asserts nothing, so it passes on every backend regardless of behavior." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877085)
- "The emulator tests return early and report `ok` when `BIGTABLE_EMULATOR_HOST` is unset" [#1154 item 27](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Please run the pytest suites in it, `test_concurrency.py` included, and add the `--features bigtable` clippy command to `clippy.yml`." [#1154 item 21](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Two concurrent invocations therefore destroy each other even on different ports" (test harness container names) [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)
- "Please make scan errors fail the test (or retry) instead of silently truncating the count." [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5218855240)
- Gates checked by reviewers: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --lib`, release build, Rust integration, Python suite ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)). Also MSRV, notices-current, and CodeQL ([#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)). Also `cargo package --workspace`, `devtools/check-crate-packages`, and licenses of new dependencies ([#1154](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)).

### 5.12 Operations and security

- "Missing encryption key is handled differently to Postgres, and it can panic." [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298)
- "`MongoStorageConfig` derives `Serialize` over `connection_string` ... so `user:pass@` can leave the process" Same comment.
- "Re-running init against a cluster where the `extenddb` role already exists produces a config the server cannot start with." [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877062)
- CodeQL "Cleartext logging of sensitive information" (account_id, username) on #338 inline comments by `github-advanced-security[bot]`, cited by the reviewer as a red check ([#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729)).
- "`extenddb destroy` deletes every table in the instance whose name starts with `t` ... Please delete the tables the catalog names" [#1154 item 14](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "`dev_mode` gives allow-all to any user named `__dev_admin__`, in a production build" [#1154 item 15](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "`serve` reads no catalog status and takes no serving registration ... ADR-0023 decisions 5 to 7 require both" [#1154 item 17](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "The 120 s migration lease is never renewed, and a run continues after it lapses" [#1154 item 18](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Long-term access keys lack the `AKIAEXTENDDB` and `extenddb` prefixes" [#1154 item 16](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Credential lookup errors reach unauthenticated callers with internal text" [#1154 item 32](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "Backup / PITR / export: not covered here, fine to defer to a follow-up RFC, but let's note that the effective PITR/export window will differ" [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379). Later: "ExportTableToPointInTime is a paged Scan with no point in time, and section 7 should say so." [#186](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582)
- "UpdateItem and the transacted Update don't check the item size after the update" [#1154 item 3](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)

### 5.13 Error fidelity (RFC-0003 9.x)

- "Bigtable INVALID_ARGUMENT, OUT_OF_RANGE and UNIMPLEMENTED reach the client as ValidationException with the gRPC text ... please map them to `Internal`." [#1154 item 36](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "`map_catalog_err` matches strings that tonic doesn't print ... Please carry the gRPC status through the catalog layer" [#1154 item 19](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- "main now has a StorageError::Unsupported variant, which is what the BackupEngine stubs should return instead of Internal" [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5451776393)
- "For a table with no backups, DynamoDB answers ListBackups with an empty list ... Please refuse CreateBackup only" [#1154 item 31](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436)
- Exact service messages matter: [#1154 items 29, 30](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436).

## 6. Open questions a Valkey RFC must take a position on

### RFC-0002 Unresolved questions (`extenddb@2ef5613:docs/rfcs/0002-backend-plugin-policy.md:315-329`)

| # | Question | Why it matters for Valkey |
|---|---|---|
| 1 | Security review process (`:317`) | Valkey AUTH and ACL users, TLS, and credentials in the connection URL are all in scope. Reviewers already flag secrets in `Serialize` configs, missing-TLS guards, and dev auth bypasses (5.12). State the ACL user, its command and key-pattern grants, and the TLS default. |
| 2 | Conformance test ownership (`:319`) | An out-of-tree crate cannot use the in-tree `devtools/run-tests` without a copy of the repo. Say whether the Valkey CI checks out ExtendDB at a pinned tag and runs `--all`, and how results get published per RFC-0002 (`:64`). |
| 3 | Credentials for cloud backends (`:321-324`) | A Valkey container needs no secrets in CI. Managed Valkey (ElastiCache, MemoryDB) does. State whether it is a supported target and who runs its CI. |
| 4 | Trait stability (`:326-329`) | The trait "still changes" and is outside the versioning policy (`extenddb@2ef5613:docs/versioning.md:46`). A third-party crate must pin an exact `extenddb-*` version and track every release. Say how. MongoDB was asked to rebase because "Our commit `db0baba` added `account_id` to `Storage::get_stream_records` *after* you forked" ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589)). |

Positions implied by the body of RFC-0002 that are still open:

| Topic | Where | Why it matters for Valkey |
|---|---|---|
| Trait-based vs operation-based conformance | `:155-205` ("Current recommendation: Start with trait-based"), also asked in [#176](https://github.com/ExtendDB/extenddb/pull/176#discussion_r3462616785) | Valkey cluster mode cannot run multi-slot `MULTI/EXEC` or Lua. `transact_*` sits in mandatory `DataEngine` (`extenddb@2ef5613:crates/storage/src/lib.rs:481`, `:509`). Choose: keep a whole table in one slot via hash tags (no transaction limit, but no scale-out per table), run a 2PC ledger like Cassandra (`extenddb@2ef5613:docs/rfcs/draft-cassandra-backend.md:99-125`), or return `Unsupported`. |
| "This classification may be refined" | `:151` | The table in section 4 shows almost all "optional" traits are compile-time required. State which ones return `Unsupported`, per RFC-0002 rule 5 (`:64`). |
| Capability discovery | `:87-99` ("ExtendDB should provide") | Not built. A Valkey backend lacking transactions or streams must refuse them through `StorageError::Unsupported`, not a manifest. |
| Mono-repo vs third-party | `:29-50` vs `:260-267` | Decide whether Valkey targets in-tree (tiers, CODEOWNERS, ExtendDB CI) or out-of-tree (no endorsement, optional listing). Section 0 covers this. |
| Compatibility matrix "Partial" row | `:77` vs all-or-nothing at `:60` | The example allows "Transactions: Partial", but the rule forbids it. If Valkey supports only single-slot transactions, say which rule applies. |

### RFC-0003

RFC-0003 has no Unresolved questions section. Its review left three unanswered points ([#214](https://github.com/ExtendDB/extenddb/pull/214)): the "litmus test" tenet (`jcshepherd`, [r3590849870](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590849870)), whether the front end rejects out-of-range numbers ([r3590856738](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590856738)), and what "strictly ordered" means for streams ([r3590910786](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590910786)). The approval said "we can refine it as needed" ([#214](https://github.com/ExtendDB/extenddb/pull/214#pullrequestreview-5633240050)).

These criteria need a Valkey-specific position:

| Criterion | Why it matters for Valkey |
|---|---|
| 1.3 numeric precision | Sorted-set scores are IEEE doubles (about 15 to 17 digits). N sort keys must use an order-preserving lex encoding (`ZRANGEBYLEX`), or be rejected above a documented precision. |
| 1.4, 7.4 binary and string order | `ZRANGEBYLEX` compares with memcmp, which matches DynamoDB, but only if the composite encoding is order-preserving (#186 B3). |
| 3.1, 3.2, 5.1 one atomic unit for data, index, stream, and token | In cluster mode these keys must share a hash slot, or the backend needs a ledger. Stream records keyed by shard will not share the item's slot unless the design puts them there. |
| 3.5 TransactGetItems snapshot | `MULTI/EXEC` or a Lua read is atomic only within one slot. |
| 4.5 read-your-writes | Replicas are asynchronous. Consistent reads must go to the primary, so `READONLY` replica reads are allowed only for eventually consistent reads. Failover can lose acknowledged writes. |
| Durability (not in RFC-0003) | With `appendfsync everysec`, an acknowledged write can be lost on crash, about one second of writes. DynamoDB acknowledges durable writes. State the fsync policy, whether `WAITAOF` or `WAIT` gates the ack (the ack point, #186 N1), and the cost. Issue [#988](https://github.com/ExtendDB/extenddb/issues/988) shows the project treats lost acknowledged writes as a bug. |
| 5.5, 10.1 retention and TTL workers | Native key `EXPIRE` emits no `REMOVE` stream record, the same gap as #142 and #186. Item TTL needs an application worker. Stream retention can use native expiry, as Cassandra does (`extenddb@2ef5613:docs/rfcs/draft-cassandra-backend.md:159-161`). |
| 8.1, 8.2 isolation | Key prefixes must use account id and table id, not table name (#207 C7). ACL key patterns can enforce the prefix. |
| 10.2 cache coherence, plus manual 12's "No Caching" (`extenddb@2ef5613:docs/manuals/12-extending-extenddb-storage.md:388-390`) | Valkey is the store, so no in-process cache should be needed. Using client-side tracking would need "explicit human approval". |
| Memory as a limit (not in RFC-0003) | The whole dataset, every GSI copy, and 24 h of stream records must fit in RAM. `maxmemory-policy` must be `noeviction`, or eviction silently drops items (9.1). |

## 7. Checklists

### Information a Valkey backend RFC must contain

Process and framing
- [ ] File `docs/rfcs/0000-valkey-backend.md`, title `RFC-0000`, `Status: Draft`, tracking issue linked. (README `:28`; [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5451776393))
- [ ] In-tree or third-party, and what is asked of ExtendDB (listing, tier, trait changes). (RFC-0002 `:260-267`)
- [ ] Tier claimed: Experimental unless CI history supports more. (README `:49-55`; [#186](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582) "state the tier as Experimental")
- [ ] Every mechanism described is in the live code path. Proposed work is labeled as proposed. (RFC-0003 6.3; [#207 M6](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#186](https://github.com/ExtendDB/extenddb/pull/186#pullrequestreview-5980357582))
- [ ] No blanket `#[allow(unused)]`. Dead code is removed. (RFC-0003 6.2; [#207 m11](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] The list of shared-crate changes, each in its own PR. (README `:12`; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877033); [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589))
- [ ] Positions on RFC-0002 unresolved questions 1 to 4 and on trait vs operation conformance. (RFC-0002 `:155-205`, `:315-329`)

Traits and capabilities
- [ ] Every trait in section 4: implemented, or returns `Unsupported`. A compatibility matrix in the README. (RFC-0002 rule 5 `:64`, `:70-78`)
- [ ] Unsupported operations give explicit errors. (RFC-0002 `:80-85`; RFC-0003 9.1; [#1154 item 31](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Vector search: declared absent (`as_vector_search` returns `None`) or designed.

Data model
- [ ] Key encoding for pk, sk, and GSI composite keys: collision-free, order-preserving, non-terminal segments escaped. (RFC-0003 1.1, 1.2, 1.4, 7.4; [#207 C9](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#186 B3](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5371285830))
- [ ] Number handling to 38 digits, or a documented rejection threshold. No double scores. (RFC-0003 1.3; [#207 C10](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379))
- [ ] Key layout per account and table id, plus behavior on table-name reuse and account delete. (RFC-0003 8.1, 8.2; [#207 C7, C11](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] Hash slot strategy in cluster mode: which keys share a slot and why. (RFC-0003 3.1, 3.5, 5.1)
- [ ] Item size limit enforced after update. (RFC-0003 9.1; [#1154 item 3](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Limits Valkey imposes that DynamoDB does not, such as key or value size and per-command argument limits. (Bigtable precedent: [#1154 items 5, 37](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))

Writes, transactions, consistency
- [ ] Conditional write protocol (Lua, `WATCH`, or versioned CAS) covering every write path, alias spellings included. (RFC-0003 4.2, 4.4, 6.1; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006876998), [r4006877004](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877004), [r4006877010](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877010))
- [ ] Unconditional writes never surface contention errors. (RFC-0003 4.1; [#207 C3](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] TransactWriteItems atomic unit: data, GSI, stream, and token. Duplicate-item rejection. Token scoped per account and released on cancel. (RFC-0003 3.1 to 3.3; [#207 C2, M4](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877022); [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379))
- [ ] CancellationReasons order and the `ALL_OLD` item. (RFC-0003 3.4; [#207 M1](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] Conflict error mapping: `TransactionCanceledException` with `TransactionConflict`, and `TransactionConflictException`. (RFC-0003 4.3)
- [ ] TransactGetItems snapshot mechanism. (RFC-0003 3.5; [#186 B2](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486))
- [ ] The ack point, and behavior for errors after the commit point. (RFC-0003 4.5; [#186 N1](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486); [#1154 item 9](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Durability: `appendfsync` setting, `WAITAOF`/`WAIT` use, and the window for losing acknowledged writes on crash and on failover. (RFC-0003 4.5, 9.1; [#186 N1](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486))
- [ ] Consistent reads never go to replicas, and config cannot override this on any client. (RFC-0003 4.5; [#207 m3](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036), [#207 guards](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298))

Indexes, query, scan
- [ ] GSI entries keyed by index keys plus base keys. Old image captured on every write. Sparse and type rules. (RFC-0003 2.1 to 2.3; [#207 C1, C6, M10](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] GSI backfill on UpdateTable: CREATING until done, with the window for writers on other servers closed. (RFC-0003 2.4; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877030); [#1154 item 13](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Multi-attribute GSI keys, or a refusal using the shared message. ([#1154 item 2](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Index write failures fail the request. (RFC-0003 9.1; [#1154 item 7](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Limit, LastEvaluatedKey, and paginated range bounds. Parallel scan completeness. (RFC-0003 7.1 to 7.3, 2.6; [#207 M7, M9, M13, M14](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] Scan order versus DynamoDB, documented. (issue [#816](https://github.com/ExtendDB/extenddb/issues/816); RFC-0002 `:83`)

Streams and TTL
- [ ] Sequence numbers commit-ordered per shard and unique across servers. (RFC-0003 5.2; [#207 C4](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877041); [#214](https://github.com/ExtendDB/extenddb/pull/214#discussion_r3590910786))
- [ ] Event types, shard stability, idempotent stream enable, closed-shard handling. (RFC-0003 5.4, 5.6, 10.3; [#207 C8, M12](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036); [#1154 items 11, 12](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Retention worker spawned via `spawn_workers`. (RFC-0003 5.5, 10.1; [#207 M11](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] TTL deletes emit `REMOVE` with the service identity. Existing items are enrolled on enable. Native `EXPIRE` is not used for items. ([#142](https://github.com/ExtendDB/extenddb/pull/142#issuecomment-4904644907); [#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379); [#1154 item 8](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Backup, restore, PITR, and export: supported or refused, plus the restore-ACTIVE ordering. ([#186](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-4904837379); [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298))

Operations and security
- [ ] Operational requirements: Valkey version, standalone vs cluster, `maxmemory-policy noeviction`, persistence config, ACL user, TLS. (template `:25-27`; Mongo precedent `extenddb@2ef5613:docs/rfcs/0000-mongodb-backend.md:195-205`)
- [ ] Target scale: tables, items, and memory. (Mongo precedent `:205`; [#1154 items 22-25](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Bootstrapper `init`, `destroy`, and `migrate`: idempotent re-init, destroy limited to the deployment's own keys, renewed migration lease, serve registration, catalog status check. ([#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877062); [#1154 items 14, 17, 18](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436); manual 12 `:443`)
- [ ] Secrets: encryption key required at start, no `Serialize` on config, no internal text to unauthenticated callers, no dev-mode bypass, `AKIAEXTENDDB` key shape. ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298); [#1154 items 15, 16, 32](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Error mapping from Valkey errors (`MOVED`, `ASK`, `TRYAGAIN`, `CLUSTERDOWN`, `LOADING`, `OOM`, connection loss) to DynamoDB errors, with no backend text leaking. (RFC-0003 9.2; [#1154 items 19, 36](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Docs: setup guide, architecture notes, troubleshooting, `differences-from-dynamodb.md` rows. (RFC-0002 `:229`; [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5095842589); [#1154 item 20](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))

Testing and CI
- [ ] CI runs `devtools/run-tests --extenddb --all --backend valkey` at 100%, plus results per trait. (RFC-0003 Required test suites `:140-148`; RFC-0002 `:64`; [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729))
- [ ] Live-service tests fail rather than skip when the server env var is unset. Harness isolated per run. ([#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877072); [#1154 item 27](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436); [#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298))
- [ ] Backend-specific regression tests in `tests/rust/`, run against both targets. ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298))
- [ ] Gates: fmt, clippy `-D warnings` on the `valkey` build, MSRV, licenses, CodeQL. ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298); [#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729); [#1154 item 21](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Runs in cluster mode and standalone, and after failover, if both are claimed. (RFC-0003 4.5; Cassandra precedent issue [#1152](https://github.com/ExtendDB/extenddb/issues/1152), 3-node CI)

### Benchmarks a Valkey backend RFC must include

RFC-0003 requires no benchmarks. Everything below comes from a stress scenario RFC-0003 names or from what a reviewer measured. Report correctness (errors and lost updates) next to throughput and p50/p99 latency, against PostgreSQL on the same host.

- [ ] Write and read throughput at 32 clients vs PostgreSQL. ([#338](https://github.com/ExtendDB/extenddb/pull/338#pullrequestreview-5199761729): "within roughly 10 percent of postgres on writes")
- [ ] Two concurrent unconditional PutItem on one key: both succeed, zero 500s. (RFC-0003 4.1, stress test `:154`)
- [ ] Two concurrent conditional PutItem with `attribute_not_exists`, plain and `#alias` spellings, at least 30 trials each: exactly one succeeds. (RFC-0003 4.2, `:155`; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006876998), [r4006877004](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877004))
- [ ] Conditional DeleteItem racing UpdateItem, and PutItem racing UpdateItem: no outcome that no serial order allows. (RFC-0003 4.4; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877019), [r4006877010](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877010))
- [ ] `UpdateItem ADD counter :one` at 50+ clients: the final counter equals the call count, with latency and error rate. (RFC-0003 4.4, `:156`; [#207 M2](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5036285036))
- [ ] TransactWriteItems racing PutItem on a shared key: only the allowed error codes, never 500. (RFC-0003 4.3, `:157`)
- [ ] TransactWriteItems throughput and latency when members span hash slots vs share one (cluster mode). (RFC-0003 3.1, 3.5)
- [ ] GSI query after a GSI key update, under concurrent writes. (RFC-0003 2.2, `:158`)
- [ ] GSI added by UpdateTable on a 10,000+ item table with a concurrent writer: index count at first ACTIVE and later, and failed writes during the build. (RFC-0003 2.4; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877030))
- [ ] Paginated `BETWEEN` Query over 3+ pages. (RFC-0003 2.6, 7.2, `:159`)
- [ ] Stream consumer during concurrent writes from two or more ExtendDB servers: no gaps, correct event types, no cross-table records. (RFC-0003 5.2, 5.3, `:160`; [#338](https://github.com/ExtendDB/extenddb/pull/338#discussion_r4006877041))
- [ ] GetRecords latency vs shard size up to 24 h at 50 writes/s (about 4.3M records), plus memory used by retained records. (RFC-0003 5.5; [#1154 item 23](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Query and Scan cost vs partition size (1M items), for base, LSI, and GSI. (RFC-0003 7.1; [#1154 item 22](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Background worker cost vs table size, such as a GSI reconciler or TTL sweep on 100M items. (RFC-0003 10.1; [#1154 item 25](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] TTL expiration rate in items per table per minute, and backlog under sustained expiry. (RFC-0003 5.5, 10.1; README known-limits column `extenddb@2ef5613:README.md:59-62`)
- [ ] Restore of a 40,000-item table under load: items readable at first ACTIVE. ([#207](https://github.com/ExtendDB/extenddb/pull/207#issuecomment-5181872298))
- [ ] Sustained parallel inserts (`test_concurrency.py`): connection faults and their error codes. (RFC-0003 9.2; [#1154 item 19](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
- [ ] Crash and failover loss: acknowledged writes lost per `appendfsync` setting and with `WAITAOF`/`WAIT`, and the latency cost of each. (RFC-0003 4.5, 9.1; [#186 N1](https://github.com/ExtendDB/extenddb/pull/186#issuecomment-5269135486))
- [ ] Memory per item, including each GSI copy and stream record, and behavior at `maxmemory`. (RFC-0003 9.1; [#1154 item 23](https://github.com/ExtendDB/extenddb/pull/1154#pullrequestreview-5980351436))
