#!/usr/bin/env python3
"""Task board management.

A task's state is the directory it lives in. Changing state means moving the
file with `git mv`, so the history stays in git.
"""
import json
import re
import shlex
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TASKS = ROOT / "docs" / "tasks"
STATES = ["backlog", "ready", "in-progress", "review", "done", "blocked", "retired"]
AGENTS = {"planner", "implementer", "verifier", "human"}

# A dependency reaches `done` only once a human merges it, so under the pull
# request flow a dependent would never be allowed to start. A parent sitting
# here has its work in the same tree as the task that depends on it, which is
# a weaker thing than verified — hence a warning rather than silence.
DEPENDENCY_PENDING_MERGE = "review"

# Closed before ADR 0014, when the verifier judged manual criteria itself. A new
# rule does not retroactively invalidate work that was verified with evidence.
PRE_0014_TASKS = {"T-004", "T-007", "T-011"}

OPEN_STATES = ("backlog", "ready", "in-progress", "review", "blocked")

# The design registry of ADR 0026: pins, artboards and token names.
DESIGN_REGISTRY = ROOT / "docs" / "design" / "pins.json"

# Built and submitted before ADR 0026 made the 'design' field required; its
# restyle to the artboards is T-091, which carries the field.
PRE_0026_TASKS = {"T-084"}

QUESTION_HEADING = re.compile(r"^### (Q-\d+)\b", re.MULTILINE)


def now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def find(task_id: str, tasks_dir: Path = None):
    """Returns (path, state) of a task, or aborts if it is missing or duplicated."""
    root = TASKS if tasks_dir is None else Path(tasks_dir)
    hits = [(p, s) for s in STATES for p in root.glob(f"{s}/{task_id}.json")]
    if not hits:
        die(f"task {task_id} does not exist")
    if len(hits) > 1:
        states = ", ".join(s for _, s in hits)
        die(f"{task_id} appears in several states ({states}). Fix it by hand.")
    return hits[0]


def die(msg: str, code: int = 1):
    print(f"error: {msg}", file=sys.stderr)
    sys.exit(code)


def load(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        die(f"{path.relative_to(ROOT)} is not valid JSON: {e}")


def save(path: Path, task: dict):
    path.write_text(
        json.dumps(task, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def git(*args) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)


# Commands that run the whole suite: they work as a quality gate ("all green")
# but do not prove a single criterion, because they fail identically no matter
# which criterion was meant to be demonstrated.
GENERIC_VERIFIES = {
    "make check",
    "make test",
    "make lint",
    "make fmt-check",
    "make board",
    "cargo test",
    "docker compose run --rm dev cargo test",
    "make validate-tasks",
    "python3 scripts/tasks.py validate",
    "make rules",
}

# Different ways of invoking the same thing: compared after normalising, so a
# criterion cannot disguise itself as another by being written differently.
VERIFY_ALIASES = {
    "python3 scripts/tasks.py validate": "make validate-tasks",
    "docker compose run --rm dev cargo test": "make test",
    "docker compose run --rm dev cargo clippy --all-targets -- -D warnings": "make lint",
    "docker compose run --rm dev cargo fmt --check": "make fmt-check",
}


# A grep proves a property only if its pattern cannot match narrative text
# that mentions the same term. A criterion forbidding hand-rolled arithmetic
# came to be satisfied by a module-doc line naming the library the hashing
# used to come from: the pattern was a bare term, and prose contains terms.
#
# What makes a pattern safe is a constraint prose does not satisfy by
# accident: a line anchor, a declaration keyword, or a key-value shape like
# `status: accepted` whose match is an assertion about a field rather than a
# mention of a word.
PROSE_FILES = (".md", ".json", ".txt")

# Sources whose doc comments and string literals can mention any term a
# criterion cares about, so a grep over them needs a constraint too.
CODE_FILES = (".rs", ".py", ".sh", ".js", ".ts")

STRUCTURAL_ANCHORS = ("^", "$", "\\b", "fn ", "impl ", "use ", "pub ", "//!", "///")


def _is_bare_term(pattern: str) -> bool:
    """Is this pattern a word, or an alternation of words, and nothing more?

    A bare term matches wherever the word appears, prose included. Anything
    carrying its own constraint — an anchor, a keyword, a `key: value` shape,
    a multi-word phrase — is not bare.
    """
    body = pattern.strip("()")
    for branch in body.split("|"):
        branch = branch.strip()
        if not branch:
            return False
        # A `key: value` match asserts a field's content, not a mention.
        if ":" in branch or "=" in branch:
            return False
        # A phrase of several words is a sentence-level claim; treating it as
        # bare would flag criteria whose artifact genuinely IS the prose.
        if len(branch.split()) > 1:
            return False
        if not re.fullmatch(r"[\w.*+?\[\]-]+", branch):
            return False
    return True


# The guard the DoD of the task that introduced this rule mutates away, to
# prove the harness fixture behind it is not a hardcoded label. Renaming it
# silently disables that proof.
PROSE_SATISFIABLE_MARKER = True


def prose_satisfiable(verify: str) -> str:
    """Why this `verify` can be satisfied by narrative text, or "" if it cannot.

    Only greps that read a file are considered: one fed by a pipe checks the
    output of a command, and prose in the repository cannot forge that.
    """
    if not PROSE_SATISFIABLE_MARKER:
        return ""

    v = " ".join(verify.split())
    if not re.search(r"(^|\s)grep\b", v):
        return ""

    for segment in re.split(r"&&|\|\||;", v):
        seg = segment.strip()
        if not re.match(r"^!?\s*grep\b", seg):
            continue
        # `! grep` asserts absence. Prose can break it, but it cannot make it
        # pass while the property is broken, which is the defect at issue.
        if seg.startswith("!"):
            continue

        try:
            tokens = shlex.split(seg)
        except ValueError:
            continue

        operands = [t for t in tokens[1:] if not t.startswith("-")]
        if len(operands) < 2:
            continue
        pattern, files = operands[0], operands[1:]

        if any(a in pattern for a in STRUCTURAL_ANCHORS) or not _is_bare_term(pattern):
            continue

        for f in files:
            if f.endswith(PROSE_FILES):
                return (
                    f"greps the bare term '{pattern}' in {f}, a document whose "
                    "narrative text can contain it while the property is broken"
                )
            if f.endswith(CODE_FILES):
                return (
                    f"greps the bare term '{pattern}' in {f}, which a doc comment "
                    "mentioning it satisfies. Anchor the pattern (for example "
                    "'^use sha2::') or point the criterion at a test instead"
                )
    return ""


def canonical(verify: str) -> str:
    """Canonical form of a command, to detect disguised duplicates."""
    v = " ".join(verify.split())
    return VERIFY_ALIASES.get(v, v)


def is_generic(verify: str) -> bool:
    """Does the command run the whole suite instead of one specific test?

    A command is generic when it does not filter by a specific test: `cargo
    test`, `cargo test --test file` or `make check` all run a set and fail the
    same way whichever criterion was meant to be demonstrated.
    """
    v = " ".join(verify.split())
    if v in GENERIC_VERIFIES:
        return True
    if "cargo test" not in v:
        return False
    if "--exact" in v:
        return False
    parts = v.split()
    if "--test" in parts:
        i = parts.index("--test")
        # Generic when nothing follows the file name to filter a test.
        return len(parts) <= i + 2
    return v.endswith("cargo test")


def log_entry(task: dict, agent: str, action: str, note: str = ""):
    task.setdefault("log", []).append(
        {"ts": now(), "agent": agent, "action": action, "note": note}
    )


def cmd_board():
    """Task board grouped by state."""
    total = 0
    for state in STATES:
        files = sorted((TASKS / state).glob("*.json"))
        if not files:
            continue
        print(f"\n  {state.upper()}  ({len(files)})")
        for f in files:
            t = load(f)
            dod = t.get("dod", [])
            deps = t.get("depends_on") or []
            bits = [f"{len(dod)} criteria"]
            if deps:
                bits.append(f"after {','.join(deps)}")
            if t.get("estimate_h"):
                bits.append(f"~{t['estimate_h']}h")
            print(f"    {t.get('id','?'):<7} {t.get('title','(untitled)')}")
            print(f"            {' · '.join(bits)}")
            total += 1
    if total == 0:
        print("\n  Empty board. Run the planner to create tasks.\n")
    else:
        print(f"\n  {total} tasks\n")


def cmd_show(task_id: str):
    path, state = find(task_id)
    t = load(path)
    print(f"\n  {t['id']}  [{state}]  {t['title']}\n")
    if t.get("why"):
        print(f"  Why: {t['why']}\n")
    scope = t.get("scope", {})
    if scope.get("in"):
        print("  In scope:")
        for s in scope["in"]:
            print(f"    + {s}")
    if scope.get("out"):
        print("  OUT of scope:")
        for s in scope["out"]:
            print(f"    - {s}")
    print("\n  DoD:")
    for i, c in enumerate(t.get("dod", []), 1):
        print(f"    {i}. {c.get('check','?')}")
        print(f"       $ {c.get('verify','(no command)')}")
    if t.get("adr"):
        print(f"\n  ADRs: {', '.join(t['adr'])}")
    if t.get("depends_on"):
        print(f"  Depends on: {', '.join(t['depends_on'])}")
    print("\n  Log:")
    for e in t.get("log", []):
        note = f" — {e['note']}" if e.get("note") else ""
        print(f"    {e['ts']}  {e['agent']:<12} {e['action']}{note}")
    print()


def cmd_verify(task_id: str, tasks_dir: Path = None):
    """Runs the DoD verify commands. Does not change state: that is the verifier's job."""
    path, _ = find(task_id, tasks_dir)
    t = load(path)
    dod = t.get("dod", [])
    if not dod:
        die(f"{task_id} has no DoD: nothing to verify")

    failed, manual, resolved = [], [], []
    for i, c in enumerate(dod, 1):
        check = c.get("check", "?")
        verify = c.get("verify", "")
        print(f"\n─── {i}/{len(dod)}  {check}")
        if verify == "manual" or not verify:
            by = c.get("resolved_by")
            if by:
                print(f"    MANUAL - resolved by {by.get('who', '?')} at {by.get('ts', '?')}")
                resolved.append(check)
            else:
                print("    MANUAL - requires human judgement")
                manual.append(check)
            continue
        print(f"    $ {verify}")
        r = subprocess.run(verify, shell=True, cwd=ROOT)
        if r.returncode == 0:
            print("    OK")
        else:
            print(f"    FAILS (exit code {r.returncode})")
            failed.append(check)

    print("\n" + "─" * 60)
    passed = len(dod) - len(failed) - len(manual) - len(resolved)
    summary = f"  {passed} pass \u00b7 {len(failed)} fail \u00b7 {len(manual)} manual"
    if resolved:
        summary += f" \u00b7 {len(resolved)} resolved by the owner"
    print(summary)
    if failed:
        print("\n  Failing:")
        for c in failed:
            print(f"    - {c}")
    if manual:
        print("\n  Awaiting human judgement:")
        for c in manual:
            print(f"    ? {c}")
    print()
    sys.exit(1 if failed else 0)


def move(task_id: str, target: str, agent: str, action: str, note: str = ""):
    path, state = find(task_id)
    if state == target:
        die(f"{task_id} is already in {target}")
    t = load(path)
    log_entry(t, agent, action, note)
    save(path, t)

    dest = TASKS / target / path.name
    r = git("mv", str(path.relative_to(ROOT)), str(dest.relative_to(ROOT)))
    if r.returncode != 0:
        # File not tracked by git yet: move it on the filesystem.
        path.rename(dest)
    print(f"{task_id}: {state} -> {target}")
    if note:
        print(f"  {note}")


def annotate(task_id: str, agent: str, note: str, tasks_dir: Path = None):
    """Appends a log note to a task without moving it.

    A note is not a transition: it records something about a task and leaves it
    in whatever state it is already in. It never stands in for a state change
    the work needs — rewriting a DoD goes back to `ready`, not into a note.
    """
    if agent not in AGENTS:
        die(f"unknown agent '{agent}'. One of: {', '.join(sorted(AGENTS))}")
    if not note:
        die('a note needs text: make note T-NNN A=agent N="what happened"')
    path, state = find(task_id, tasks_dir)
    t = load(path)
    log_entry(t, agent, "note", note)
    save(path, t)
    print(f"{task_id}: note added ({state}, {agent})")
    print(f"  {note}")


TASK_FILE = re.compile(r"docs/tasks/[^/]+/(T-\d+)\.json$")


def local_branches() -> list:
    r = git("for-each-ref", "--format=%(refname:short)", "refs/heads")
    if r.returncode != 0:
        return []
    return [b for b in r.stdout.split() if b]


def branch_ids():
    """Every task id that exists on some local branch.

    The working tree is one branch's view. An id taken on another branch is
    still taken: under the pull request flow the two merge, and ADR 0006 rests
    on a task file being the record of exactly one task.
    """
    found = set()
    for branch in local_branches():
        r = git("ls-tree", "-r", "--name-only", branch, "--", "docs/tasks")
        if r.returncode != 0:
            continue
        for line in r.stdout.splitlines():
            m = TASK_FILE.search(line.strip())
            if m:
                found.add(m.group(1))
    return found


def tree_ids() -> set:
    return {
        p.stem
        for s in STATES
        for p in (TASKS / s).glob("T-*.json")
        if p.stem.split("-")[1].isdigit()
    }


def _number(task_id: str) -> int:
    return int(task_id.split("-")[1])


def cmd_next_task():
    """Next free id, considering every state and every local branch."""
    ids = [_number(t) for t in tree_ids() | branch_ids()]
    print(f"T-{max(ids) + 1 if ids else 1:03d}")


def _blob(ref: str, path: str) -> str:
    r = git("show", f"{ref}:{path}")
    return r.stdout if r.returncode == 0 else ""


def _contents_since(base: str, ref: str, tid: str) -> set:
    """Every content `tid` had, in any state directory, in base..ref.

    `-m` diffs merges too: a conflict resolution is a content no parent has.
    """
    r = git(
        "log", "-m", "--raw", "--no-abbrev", "--format=", f"{base}..{ref}",
        "--", f"docs/tasks/*/{tid}.json",
    )
    blobs = {
        fields[3]
        for fields in (line.split() for line in r.stdout.splitlines())
        if len(fields) >= 4 and fields[0].startswith(":") and fields[3].strip("0")
    }
    return {git("cat-file", "blob", b).stdout for b in blobs}


def branch_conflicts() -> list:
    """Ids whose file was changed independently on the working tree and a branch.

    Two branches can each hold a `T-NNN.json` describing a different task:
    `next-task` on one of them never saw the other, and merging would leave
    one id for two tasks. The comparison is against the merge base, because a
    branch simply carrying an older copy of the same task is not a conflict —
    only both sides having moved from a common version is. When the id is
    newer than the merge base, any content it had on both sides since then is
    a common version: a branch rebuilt from copies of this one's commits
    carries the same task, not another one.
    """
    problems = []
    current = git("rev-parse", "HEAD").stdout.strip()
    here = {}
    for state in STATES:
        for path in (TASKS / state).glob("T-*.json"):
            here[path.stem] = (str(path.relative_to(ROOT)), path.read_text(encoding="utf-8"))

    for branch in local_branches():
        head = git("rev-parse", branch).stdout.strip()
        if not head or head == current:
            continue
        base = git("merge-base", branch, "HEAD").stdout.strip()
        if not base:
            continue
        r = git("ls-tree", "-r", "--name-only", branch, "--", "docs/tasks")
        if r.returncode != 0:
            continue
        for line in r.stdout.splitlines():
            line = line.strip()
            m = TASK_FILE.search(line)
            if not m or m.group(1) not in here:
                continue
            tid = m.group(1)
            mine_path, mine = here[tid]
            theirs = _blob(branch, line)
            if theirs == mine:
                continue
            # The merge base may hold the task under a different state
            # directory, so look it up by id rather than by path.
            common = next(
                (b for b in (_blob(base, f"docs/tasks/{st}/{tid}.json") for st in STATES) if b),
                "",
            )
            if not common:
                shared = _contents_since(base, "HEAD", tid) & _contents_since(base, branch, tid)
                if theirs in shared or mine in shared:
                    continue
            elif theirs == common or mine == common:
                continue
            problems.append(
                f"{mine_path}: branch '{branch}' holds a {tid}.json that "
                "diverged from the common version. Two branches cannot own "
                "one id (ADR 0006)"
            )
    return problems


def cmd_next_adr():
    adrs = [
        int(p.stem.split("-")[0])
        for p in (ROOT / "docs" / "adr").glob("[0-9]*.md")
        if p.stem.split("-")[0].isdigit()
    ]
    print(f"{max(adrs) + 1 if adrs else 1:04d}")


def report_path(path: Path, tasks_dir: Path) -> str:
    """How a task file is named in validator output.

    Relative to the repository for the live tree; relative to the task
    directory itself when validating somewhere else, so a temporary fixture
    directory does not leak an absolute path into the message.
    """
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path.relative_to(tasks_dir.parent))


def load_design_registry() -> tuple:
    """(registered 'key/board' names, registered token names) from pins.json."""
    if not DESIGN_REGISTRY.exists():
        die("docs/design/pins.json is missing; every task 'design' is checked against it (ADR 0026)")
    reg = load(DESIGN_REGISTRY)
    boards = {
        f"{key}/{board}"
        for key, artifact in (reg.get("artifacts") or {}).items()
        for board in (artifact.get("boards") or [])
    }
    return boards, set(reg.get("tokens") or [])


def open_question_ids(tasks_dir: Path) -> set:
    """Ids with a '### Q-NNN' heading in the tree's OPEN-QUESTIONS.md."""
    path = tasks_dir / "OPEN-QUESTIONS.md"
    if not path.exists():
        return set()
    return set(QUESTION_HEADING.findall(path.read_text(encoding="utf-8")))


def design_problems(design, boards: set, tokens: set, questions: set) -> list:
    """What is wrong with a task's 'design' field (ADR 0026 section 9)."""
    if not isinstance(design, dict):
        return ["'design' must be an object"]
    problems = []

    named = design.get("boards") or []
    reason = design.get("no_board")
    has_reason = isinstance(reason, str) and reason.strip() != ""
    if not isinstance(named, list):
        problems.append("design 'boards' must be a list of 'key/board' names")
        named = []
    if named and reason is not None:
        problems.append("design has both 'boards' and 'no_board'; it is one or the other")
    if not named and not has_reason:
        problems.append("design names no artboard and gives no 'no_board' reason")
    for i, board in enumerate(named, 1):
        if not isinstance(board, str):
            problems.append(f"design board {i} must be a string 'key/board' name")
        elif board not in boards:
            problems.append(
                f"design names unknown artboard '{board}', not registered in "
                "docs/design/pins.json"
            )

    used = design.get("tokens")
    if used is None:
        used = []
    if not isinstance(used, list):
        problems.append("design 'tokens' must be a list of token names")
        used = []
    if named and not used:
        problems.append("design names artboards but no tokens")
    for i, token in enumerate(used, 1):
        if not isinstance(token, str):
            problems.append(f"design token {i} must be a string token name")
        elif token not in tokens:
            problems.append(
                f"design names unknown token '{token}', not registered in "
                "docs/design/pins.json"
            )

    gaps = design.get("gaps") or []
    if not isinstance(gaps, list):
        problems.append("design 'gaps' must be a list of objects with 'what' and 'question'")
        gaps = []
    for i, gap in enumerate(gaps, 1):
        if not isinstance(gap, dict) or not gap.get("what"):
            problems.append(f"design gap {i} has no 'what'")
            continue
        question = gap.get("question") or ""
        if not isinstance(question, str):
            problems.append(f"design gap {i}'s question must be a string 'Q-NNN'")
        elif question not in questions:
            problems.append(
                f"design gap {i} cites '{question}', which has no '### {question or 'Q-NNN'}' "
                "heading in OPEN-QUESTIONS.md"
            )
    return problems


def cmd_validate(tasks_dir: Path = None):
    """Checks that the tasks comply with the schema.

    `tasks_dir` defaults to the live tree; the harness points it at a
    temporary directory so its fixtures never touch `docs/tasks/`.

    Two severities:

    * **Problems** (blocking): defects that can be fixed right now, such as a
      new log entry with a made-up date or a fragile DoD in an open task.
    * **Warnings** (informational): inherited defects that cannot be fixed
      without breaking another rule - a DoD already verified with evidence, or
      a chronological jump in an append-only log. They exist so the pattern is
      not repeated, not to leave the validator permanently red.
    """
    live = tasks_dir is None
    tasks_dir = TASKS if tasks_dir is None else Path(tasks_dir)
    problems = []
    warnings = []
    seen = {}
    registry, questions = None, set()

    for state in STATES:
        for path in sorted((tasks_dir / state).glob("*.json")):
            rel = report_path(path, tasks_dir)
            t = load(path)

            for field in ("id", "title", "why", "scope", "dod", "log"):
                if not t.get(field):
                    problems.append(f"{rel}: missing '{field}'")

            # Required like the rest, but a new required field must not turn
            # every already closed task into an error: on `done` it warns.
            mc = t.get("manual_check")
            if not mc:
                msg = (
                    f"{rel}: missing 'manual_check' (2-4 steps a human runs to see "
                    "the work, with what to expect from each)"
                )
                (warnings if state == "done" else problems).append(msg)
            elif not isinstance(mc, list):
                problems.append(f"{rel}: 'manual_check' must be a list of steps")
            else:
                if not 2 <= len(mc) <= 4:
                    msg = (
                        f"{rel}: 'manual_check' has {len(mc)} step(s); keep it to 2-4 "
                        "so a person actually runs it"
                    )
                    (warnings if state == "done" else problems).append(msg)
                for i, step in enumerate(mc, 1):
                    if not isinstance(step, dict):
                        problems.append(
                            f"{rel}: manual_check step {i} must be an object "
                            "with 'step' and 'expect'"
                        )
                        continue
                    for key in ("step", "expect"):
                        if not step.get(key):
                            problems.append(
                                f"{rel}: manual_check step {i} has no '{key}'"
                            )

            tid = t.get("id")
            if tid and tid != path.stem:
                problems.append(f"{rel}: id '{tid}' does not match the file name")
            if tid:
                if tid in seen:
                    problems.append(f"{rel}: duplicate id, already in {seen[tid]}")
                seen[tid] = state

            scope = t.get("scope") or {}
            if isinstance(scope, dict) and not scope.get("in"):
                problems.append(f"{rel}: scope.in is empty")

            dod = t.get("dod") or []
            for i, c in enumerate(dod, 1):
                if not c.get("check"):
                    problems.append(f"{rel}: criterion {i} has no 'check'")
                if not c.get("verify"):
                    problems.append(
                        f"{rel}: criterion {i} has no 'verify' (use \"manual\" for human judgement)"
                    )

            # Retiring a task withdraws it unbuilt, so the log has to say
            # what withdrew it. Its criteria are moot: nothing judges a design
            # that will not be built (ADR 0014 does not apply here).
            if state == "retired":
                retired_by = [
                    entry for entry in (t.get("log") or [])
                    if (entry.get("action") or "") == "retired"
                    and (entry.get("note") or "").strip()
                ]
                if not retired_by:
                    problems.append(
                        f"{rel}: is retired but no log entry with action "
                        "'retired' says what withdrew it"
                    )

            # A manual criterion is the owner's to close (ADR 0014), so a
            # task cannot be done while one is unresolved.
            if state == "done":
                for i, c in enumerate(dod, 1):
                    if (c.get("verify") or "").strip() != "manual":
                        continue
                    if c.get("resolved_by"):
                        continue
                    # Tasks closed before ADR 0014 were judged by the verifier.
                    # A new rule does not retroactively invalidate work that was
                    # verified with evidence, so those warn; anything closed
                    # afterwards is an error.
                    closed_before_the_rule = t.get("id", "") in PRE_0014_TASKS
                    msg = (
                        f"{rel}: criterion {i} is manual and unresolved. "
                        "The owner closes it (ADR 0014)"
                    )
                    (warnings if closed_before_the_rule else problems).append(msg)

            # A grep that narrative text can satisfy proves nothing: it
            # survives the removal of the property it names. On `done` it
            # warns, like every other inherited defect, because the DoD of a
            # closed task is not rewritten.
            for i, c in enumerate(dod, 1):
                why = prose_satisfiable(c.get("verify") or "")
                if not why:
                    continue
                msg = f"{rel}: criterion {i} is a prose-satisfiable grep: it {why}"
                (warnings if state == "done" else problems).append(msg)

            # Two different criteria sharing a command are not proven
            # separately: if only one held, both would pass anyway.
            by_cmd = {}
            for i, c in enumerate(dod, 1):
                raw = c.get("verify") or ""
                if not raw.strip() or raw.strip() == "manual":
                    continue
                by_cmd.setdefault(canonical(raw), []).append(i)
            for v, idxs in by_cmd.items():
                if len(idxs) < 2:
                    continue
                nums = ", ".join(str(i) for i in idxs)
                # A repeated command proves nothing about two distinct
                # criteria, generic or not: when it fails, which one failed is
                # unknowable.
                reason = (
                    "the generic command" if is_generic(v) else "exactly the same command"
                )
                msg = (
                    f"{rel}: criteria {nums} share {reason} '{v}'. "
                    "Point each one at what proves it so they fail separately"
                )
                (warnings if state == "done" else problems).append(msg)

            # The log is append-only, so an existing disorder is NOT fixed by
            # editing entries: it is reported and documented with a new entry.
            # What is an error is appending an entry dated before the last one,
            # because that is avoidable.
            log = t.get("log") or []
            stamps = [e.get("ts", "") for e in log]
            if stamps != sorted(stamps):
                culprits = [
                    i for i in range(1, len(stamps)) if stamps[i] < stamps[i - 1]
                ]
                last = max(culprits) if culprits else 0
                if last == len(stamps) - 1:
                    problems.append(
                        f"{rel}: the last log entry is dated before the previous one "
                        f"({stamps[last]} < {stamps[last - 1]}). "
                        "Use `make now`, do not make the date up"
                    )
                else:
                    warnings.append(
                        f"{rel}: the log has {len(culprits)} inherited chronological "
                        "jump(s) from hand-written dates. They are not edited (the log "
                        "is append-only): they stay documented in the log itself"
                    )

            for e in t.get("log") or []:
                if e.get("agent") not in AGENTS:
                    problems.append(f"{rel}: unknown agent '{e.get('agent')}'")

            for dep in t.get("depends_on") or []:
                if not any((tasks_dir / s / f"{dep}.json").exists() for s in STATES):
                    problems.append(f"{rel}: depends on {dep}, which does not exist")

            if state in OPEN_STATES:
                if "design" in t:
                    if registry is None:
                        registry = load_design_registry()
                        questions = open_question_ids(tasks_dir)
                    for p in design_problems(t["design"], *registry, questions):
                        problems.append(f"{rel}: {p}")
                elif "0017" in (t.get("adr") or []) and t.get("id") not in PRE_0026_TASKS:
                    problems.append(
                        f"{rel}: has no 'design'. An open task under ADR 0017 names the "
                        "artboards and tokens it implements, or why it implements none "
                        "(ADR 0026)"
                    )

    # A task in ready/in-progress with unfinished dependencies breaks the flow.
    # A retired dependency is not satisfied: it was withdrawn, not delivered, so
    # whatever depended on it has to be rescoped rather than quietly released.
    for state in ("ready", "in-progress"):
        for path in (tasks_dir / state).glob("*.json"):
            t = load(path)
            rel = report_path(path, tasks_dir)
            for dep in t.get("depends_on") or []:
                if (tasks_dir / "retired" / f"{dep}.json").exists():
                    problems.append(
                        f"{rel}: is in {state} but depends on {dep}, "
                        "which is retired. Rescope it"
                    )
                elif (tasks_dir / "done" / f"{dep}.json").exists():
                    continue
                elif (tasks_dir / DEPENDENCY_PENDING_MERGE / f"{dep}.json").exists():
                    warnings.append(
                        f"{rel}: is in {state} while {dep} is in "
                        f"{DEPENDENCY_PENDING_MERGE}, not done. Accepted because "
                        f"{dep}'s work is in this tree; it is not verified yet"
                    )
                else:
                    problems.append(
                        f"{rel}: is in {state} but {dep} is not in done"
                    )

    # Only for the live tree: a fixture directory has no branches of its own,
    # and the repository's would be the wrong subject.
    if live:
        problems.extend(branch_conflicts())

    if warnings:
        print(f"{len(warnings)} warnings (non-blocking):\n")
        for w in warnings:
            print(f"  {w}")
        print()

    if problems:
        print(f"{len(problems)} problems:\n")
        for p in problems:
            print(f"  {p}")
        sys.exit(1)

    print(f"{len(seen)} valid tasks")


def cmd_check_adr_index():
    """The index must agree with each ADR's own status.

    A stale index is worse than no index: it is read as the source of truth for
    which decisions are in force.
    """
    adr_dir = ROOT / "docs" / "adr"
    index = (adr_dir / "README.md").read_text(encoding="utf-8")
    problems = []

    for path in sorted(adr_dir.glob("[0-9]*.md")):
        declared = ""
        for line in path.read_text(encoding="utf-8").splitlines()[:10]:
            if line.startswith("status:"):
                declared = line.split(":", 1)[1].strip()
                break
        if not declared:
            problems.append(f"{path.name}: no status in the front matter")
            continue

        row = next((ln for ln in index.splitlines() if f"({path.name})" in ln), None)
        if row is None:
            problems.append(f"{path.name}: missing from the index")
            continue
        if declared not in row:
            problems.append(
                f"{path.name}: status is '{declared}' but the index row says otherwise"
            )

    if problems:
        print(f"{len(problems)} problem(s):\n")
        for prob in problems:
            print(f"  {prob}")
        sys.exit(1)
    print("the ADR index agrees with every ADR status")


USAGE = """usage: tasks.py <command> [args]

  board                    board grouped by state
  show T-NNN               task detail
  verify T-NNN             run the DoD verify commands
  validate [dir]           check the schema (default: docs/tasks)
  next-task | next-adr     next free id

  note T-NNN <agent> <text>  append a log note, no state change

  ready T-NNN [note]       backlog -> ready        (planner)
  start T-NNN              -> in-progress          (implementer)
  submit T-NNN [note]      -> review               (implementer)
  pass T-NNN [note]        -> done                 (verifier)
  fail T-NNN <reason>      -> ready                (verifier)
  block T-NNN <reason>     -> blocked
  unblock T-NNN [note]     blocked -> ready        (planner)
"""

# Keyed on the target state, so only real transitions belong here. A note has
# no target — it stays where it is — and lives in `annotate` instead.
MOVES = {
    "ready":   ("ready",       "planner",     "readied"),
    "start":   ("in-progress", "implementer", "started"),
    "submit":  ("review",      "implementer", "submitted"),
    "pass":    ("done",        "verifier",    "passed"),
    "fail":    ("ready",       "verifier",    "failed"),
    "block":   ("blocked",     "implementer", "blocked"),
    "unblock": ("ready",       "planner",     "unblocked"),
    "retire":  ("retired",     "human",       "retired"),
}


def main():
    if len(sys.argv) < 2:
        print(USAGE)
        sys.exit(2)
    cmd, args = sys.argv[1], sys.argv[2:]

    if cmd == "board":
        cmd_board()
    elif cmd == "validate":
        cmd_validate(Path(args[0]) if args else None)
    elif cmd == "next-task":
        cmd_next_task()
    elif cmd == "next-adr":
        cmd_next_adr()
    elif cmd == "check-adr-index":
        cmd_check_adr_index()
    elif cmd in ("show", "verify"):
        if not args:
            die(f"{cmd} needs a task id")
        (cmd_show if cmd == "show" else cmd_verify)(args[0])
    elif cmd == "note":
        if len(args) < 2:
            die('note needs a task id and an agent: make note T-NNN A=agent N="what"')
        annotate(args[0], args[1],
                 os.environ.get("TASK_NOTE") or " ".join(args[2:]))
    elif cmd in MOVES:
        if not args:
            die(f"{cmd} needs a task id")
        target, agent, action = MOVES[cmd]
        # TASK_NOTE carries newlines and quotes that a shell word cannot.
        note = os.environ.get("TASK_NOTE") or " ".join(args[1:])
        if cmd in ("fail", "block") and not note:
            die(f"{cmd} needs a reason: make {cmd} T-NNN \"why\"")
        move(args[0], target, agent, action, note)
    else:
        print(USAGE)
        sys.exit(2)


if __name__ == "__main__":
    main()
