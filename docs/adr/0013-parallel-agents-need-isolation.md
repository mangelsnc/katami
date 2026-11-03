---
status: accepted
date: 2026-09-10
deciders: [mangel]
---

# Parallel agents need an isolated tree

## Context and Problem Statement

Two implementers were launched in parallel on file sets chosen to be disjoint:
one owned `docs/adr/0009-*.md`, the other `crates/core/src/integrity.rs`. The
partition held — neither touched the other's files — and the run still broke
twice:

* One implementer's `make check` failed on a test belonging to the other's
  work, because it picked up a **compiled test binary written mid-run**. It
  misdiagnosed the cause twice before identifying it.
* A verifier's run failed on a harness self-test that had nothing to do with
  the change under review, because the harness writes fixture task files into
  the **live `docs/tasks/` tree** and validates the whole repository. A
  concurrent state transition corrupted it.

Disjoint file ownership is not enough. Agents in one working tree also share
the build cache, the `target/` directory, the task board, and any temporary
file a `verify` command creates.

## Decision Drivers

* Parallel agents are worth having: independent work finishes sooner
* A suite that fails for reasons unrelated to the change teaches people to
  ignore it, and this suite is what guards the DoD discipline
* An agent that has to diagnose infrastructure noise wastes its budget on the
  wrong problem, and may misattribute the fault to another agent's work
* Sequential execution is always available and always correct

## Considered Options

* Isolate every parallel agent in its own git worktree
* Keep one shared tree and partition files more carefully
* Run everything sequentially

## Decision Outcome

Chosen option: **more than one agent writing at a time means each one gets its
own worktree** (`make worktree N=<name>`). One writer in the main tree is fine;
concurrent readers are fine.

The rule is about *writers*, not about file overlap. Two agents whose files
never intersect still share `target/`, the task board and `/tmp`, which is
exactly how both failures happened.

Sequential execution remains the default for anything small. Parallelism is
worth a worktree's setup cost when the tasks are genuinely independent and each
is substantial; it is not worth it for two one-hour tasks, where the
coordination costs more than it saves.

### Consequences

* Good, because each agent gets its own task board and its own temporary files.
  **It does not get its own `target/` by default** -- see the amendment below,
  which corrects what this bullet originally claimed.
* Good, because a failure inside a worktree is attributable: there is only one
  writer who could have caused it.
* Good, because the orchestrator merges deliberately, one task at a time,
  instead of untangling a shared tree afterwards.
* Bad, because a worktree costs disk and a fresh build cache, so the first
  `make check` in it is slow.
* Bad, because merging is now an explicit step the orchestrator must not
  forget. A worktree left unmerged looks like lost work.
* Bad, because task state lives in the repository (ADR 0006), so two worktrees
  can both move the same task. The orchestrator assigns one task per worktree
  and never the same task twice.

### Amendment, 2026-11-03: a worktree does not isolate the build cache

This ADR originally stated that a worktree gives each agent "its own `target/`,
its own task board and its own temporary files, so no run can be corrupted by
another". **The first clause was false, and was false when it was written.**

`docker-compose.yml` pins `name: eternia`, so every worktree resolves to the
same Compose project and mounts the same `eternia_target-cache` volume at
`/work/target`. Proven on 2026-10-30 by writing a marker into `/work/target`
from a worktree's container and reading it back from the main tree's container.

**What a git worktree actually isolates:** the filesystem checkout and the task
board. **What it does not isolate:** the container build cache, which is
isolated only by the Compose project name.

**Why that matters more than it sounds.** A shared `target/` can make a
verification report success for code that would fail if rebuilt. That is
precisely how a mutation probe stops proving anything while still printing a
pass, and CLAUDE.md's rule "mutate in a scratch worktree, never a shared one"
rested on the false clause.

**What changes.** The per-worktree cache moves out of an agent's discretion and
into the Confirmation section as something a command checks. That *strengthens*
this ADR: it says below that its rule is "reviewable, not enforceable by
command", and after T-073 one half of it is enforceable. The decision itself --
one writer per tree -- is unchanged and still right, which is why this is an
amendment and ADR 0013 stays `accepted` rather than being superseded (the
owner's decision on Q-036, 2026-11-03; ADR 0024 set the precedent by correcting
ADR 0023's clause 7.3 in the same way).

T-073 implements the per-worktree cache and the stray-cleanup fix.

### Confirmation

Partly enforceable since the amendment above: **that a worktree has its own
build cache is checked by a command** (T-073). What remains reviewable only is
the rest -- nothing can detect from inside a single run that a second agent is
writing elsewhere. What is enforceable is the
harness's fixture isolation — its fixtures must not touch the live task tree
(T-012) — so that a shared tree fails loudly rather than intermittently.

That isolation is not total, and the remainder is deliberate. One harness test,
`test_the_repo_tasks_are_valid`, validates the live `docs/tasks/` because that
tree *is* its subject: it is the quality gate asserting the repository is green.
A task moving state while it runs can still make it fail. This is correct
behaviour rather than a defect — a gate that stopped reading the live tree would
stop being a gate — so it is not something T-012 or any later task removes.

The residual is therefore: **one test remains sensitive to a concurrent state
transition, and no code change can fix it.** The mitigation is the decision
above. One writer per tree means nothing transitions underneath the run; with
two writers in one tree, this test is expected to misfire, and that misfire is
evidence the rule was broken, not a flaky test to be retried.

## Pros and Cons of the Options

### One shared tree with careful file partitioning

* Good, because there is nothing to set up and nothing to merge.
* Bad, because it is what we did, and it broke twice while the partition was
  respected. The shared state is not the files.

### Everything sequential

* Good, because it is simple and always correct.
* Bad, because independent work waits for no reason. Worth choosing anyway when
  the tasks are small.

## More Information

Harness fixtures writing into `docs/tasks/` is the defect behind the second
failure. T-012 removes it by giving the validator a directory argument and
pointing every fixture at a per-run temporary tree; see T-012 for its state and
for the one live-tree reader that remains by design.
