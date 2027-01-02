# Issue tracker: GitHub

Issues and specs for this repo live as GitHub issues. Use the `gh` CLI for all operations.

## This repo vs upstream: where issues live

This configuration lives in the source repository `snowmanwa/ChasePaw` and travels with its forks. Routing depends only on the scope of the issue, never on whether the current repo is a fork or the source repo.

- **This repo**: the repository this configuration lives in — the source repo for upstream maintainers, a fork for fork developers.
- **Upstream**: `snowmanwa/ChasePaw`. When this repo is `snowmanwa/ChasePaw`, the two coincide and upstream steps happen here.

Decide by scope:

- **File in upstream `snowmanwa/ChasePaw`** when the issue is a defect reproducible on upstream `main` or in a published release, or a proposal/decision about shared behavior, APIs, data formats, docs, CI, or releases that must land in the source repo and affects all users.
- **File in this repo's Issues** when the issue exists only because of this fork's own changes, experiments, patches, build/release process, or environment; is an investigation, reproduction, or draft not yet confirmed to be an upstream issue (investigate here first, escalate once confirmed); is a local work ticket for collaborating with upstream (syncing/merging upstream, porting upstream changes, implementing or verifying an upstream issue locally — link the upstream issue); or is a difference upstream declined as `wontfix` that this fork chooses to keep.

One issue, one home. Search upstream before filing; never open unlinked duplicates in both places. Link across repos with `owner/repo#number`.

### Upstream issues

- **Create**: `gh issue create -R snowmanwa/ChasePaw --title "..." --body "..."`. Always pass `-R snowmanwa/ChasePaw` from a fork clone, even when `gh`'s default repo is the fork. State repro steps, expected vs actual, version/commit, and whether fork changes are involved.
- **Triage**: upstream maintainers apply the labels in `docs/agents/triage-labels.md` and own state changes. Fork contributors have READ access upstream only — add details in comments; do not label, assign, or close.
- **Track locally**: when work is needed in this fork, open a ticket in this repo beginning with `Upstream: snowmanwa/ChasePaw#<n>` and run it through the local triage flow.
- **Close out**: after upstream fixes or accepts it, sync upstream `main`, verify locally, then close the local ticket citing the upstream commit or release. If upstream closes it as `wontfix`, decide in the local ticket to drop it or keep it as a fork-only difference.

### Issues in this repo

- **Create**: `gh issue create` against this repo. A fork must have Issues enabled (`gh repo edit --enable-issues`) and `gh repo set-default <fork>` set once; the source repo works as-is.
- **Triage and implement**: this repo's maintainers use the same five labels and close when done. Nothing is mirrored upstream automatically.
- **Promote upstream**: once an issue meets the upstream criteria, open a new issue in `snowmanwa/ChasePaw` and put `Upstream: snowmanwa/ChasePaw#<n>` at the top of the local ticket; keep it open until the upstream outcome is known. If upstream already has an issue for it, link that one instead.

### Pull requests

Changes to the shared codebase go upstream: push a branch to the fork and open a PR against `snowmanwa/ChasePaw` `main` (`gh pr create -R snowmanwa/ChasePaw`). Changes that belong only to this fork stay in this repo.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..."`. Use a heredoc for multi-line bodies.
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'` with appropriate `--label` and `--state` filters.
- **Make an issue a sub-issue of a parent**: `gh issue create --parent <parent> ...`, or `gh issue edit <parent> --add-sub-issue <child>` afterwards (`gh` 2.94+). Older `gh`: `gh api --method POST repos/<owner>/<repo>/issues/<parent>/sub_issues -F sub_issue_id=<child-db-id>` (database id, as in **Blocking** below). Without sub-issues, put `Part of #<parent>` at the top of the child body.
- **Blocking**: GitHub's **native issue dependencies**, the canonical, UI-visible representation. Add an edge with `gh issue create --blocked-by <n>,<n> ...` or `gh issue edit <child> --add-blocked-by <blocker>` (`gh` 2.94+). Older `gh`: `gh api --method POST repos/<owner>/<repo>/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-db-id>`, where `<blocker-db-id>` is the blocker's numeric **database id** (`gh api repos/<owner>/<repo>/issues/<n> --jq .id`, _not_ the `#number` or `node_id`). Where dependencies aren't available, fall back to a `Blocked by: #<n>, #<n>` line at the top of the child body. A ticket is unblocked when every blocker is closed.
- **Count open blockers**: `gh api repos/<owner>/<repo>/issues/<n> --jq .issue_dependencies_summary.blocked_by` (open blockers only; 0 means startable). `gh issue view <n> --json blockedBy` also lists closed blockers, so filter it: `--jq '[.blockedBy.nodes[] | select(.state == "OPEN")] | length'`.
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Apply / remove labels**: `gh issue edit <number> --add-label "..."` / `--remove-label "..."`
- **Close**: post the explanation with `gh issue comment <number> --body "..."`, then `gh issue close <number>`. On an already-closed issue, `gh issue close --comment` drops the comment and still exits 0.

Check which repository `gh` targets for this clone with `gh repo set-default --view`; fork clones pin their own fork and pass `-R snowmanwa/ChasePaw` for upstream issues.

File issues only into this repo's own Issues (local-scoped) or into the upstream tracker `snowmanwa/ChasePaw` (upstream-scoped), per the routing rules above. Never file into `mattpocock/skills` (the repo these skills come from) or into any other unrelated repo. Before the first `gh issue create` of a session, confirm the target repo with `gh repo set-default --view`.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature requests; `/triage` reads this flag.)_

When set to `yes`, PRs run through the same labels and states as issues, using the `gh pr` equivalents:

- **Read a PR**: `gh pr view <number>`, then `gh pr view <number> --comments` (off a TTY, `--comments` prints only the comments, not the body), and `gh pr diff <number>` for the diff.
- **List external PRs for triage**: `gh api --paginate 'repos/{owner}/{repo}/pulls?state=open' --jq '.[] | select(.author_association | IN("OWNER","MEMBER","COLLABORATOR") | not) | {number, title, author: .user.login, author_association, labels: [.labels[].name]}'`.
- **Comment / label / close**: `gh pr comment`, `gh pr edit --add-label`/`--remove-label`, `gh pr close`.

GitHub shares one number space across issues and PRs, so a bare `#42` may be either: resolve with `gh pr view 42` and fall back to `gh issue view 42`.

## When a skill says "publish to the issue tracker"

Create a GitHub issue in the right tracker per the routing rules above: this repo's Issues for local-scoped work, `snowmanwa/ChasePaw` for upstream-scoped issues.

## When a skill says "fetch the relevant ticket"

Read it as in **Read an issue** above.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a single issue with **child** issues as tickets.

- **Map**: a single issue labelled `wayfinder:map`, holding the Notes / Decisions-so-far / Fog body. `gh issue create --label wayfinder:map`.
- **Child ticket**: an issue linked to the map as a GitHub sub-issue (see **Make an issue a sub-issue of a parent** above). Where sub-issues aren't enabled, add the child to a task list in the map body and put `Part of #<map>` at the top of the child body. Labels: `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`). Once claimed, the ticket is assigned to the driving dev.
- **Blocking**: see **Blocking** under Conventions.
- **Frontier query**: list the map's open children (`gh issue list --state open`, scoped to the map's sub-issues / task list), drop any with an open blocker (see **Count open blockers**, or an open issue in the `Blocked by` line) or an assignee; first in map order wins.
- **Claim**: `gh issue edit <n> --add-assignee @me`, the session's first write.
- **Resolve**: `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then append a context pointer (gist + link) to the map's Decisions-so-far.
