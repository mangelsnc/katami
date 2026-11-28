# The project's single command interface.
# If you need a command that is not here, add it instead of improvising it.

DC      := docker compose
DEV     := $(DC) run --rm dev
WEB     := $(DC) run --rm web
TASKS   := python3 scripts/tasks.py

# The owner's instance (ADR 0022).
INSTANCE_IMAGE := eternia-instance:local
# A project name of its own: sharing the default (the directory name) made
# `make stop --remove-orphans` delete the dev container as a stray.
INSTANCE_DC    := $(DC) -f deploy/compose.yml -p eternia-instance
INSTANCE_URL   := http://localhost:5000
# The instance has this long to answer before `make run` calls the start failed.
INSTANCE_WAIT  := 60

.DEFAULT_GOAL := help

# ── Help ────────────────────────────────────────────────────────────────────

.PHONY: help
help: ## Show this help
	@echo ''
	@echo '  Eternia - available commands'
	@echo ''
	@awk 'BEGIN {FS = ":.*##"} \
		/^# ──/ { gsub(/^# ── | ─*$$/, "", $$0); printf "\n  \033[1m%s\033[0m\n", $$0 } \
		/^[a-zA-Z0-9_-]+:.*?##/ { printf "    \033[36m%-22s\033[0m %s\n", $$1, $$2 }' \
		$(MAKEFILE_LIST)
	@echo ''

# ── Running your instance ───────────────────────────────────────────────────

.PHONY: install
install: ## Build your Eternia instance (run this first)
	docker build -f docker/Dockerfile.instance -t $(INSTANCE_IMAGE) .
	@docker image inspect $(INSTANCE_IMAGE) >/dev/null
	@echo ''
	@echo "  Your instance is built: $(INSTANCE_IMAGE)"
	@echo "  Start it with: make run"
	@echo ''

# A start that reports success before the service answers teaches the owner to
# distrust the output (ADR 0022, Confirmation), so this waits for a real 200
# and fails loudly instead of printing an address that leads nowhere.
.PHONY: run
run: ## Start your instance and wait until it answers
	@docker image inspect $(INSTANCE_IMAGE) >/dev/null 2>&1 || \
		{ echo "the instance image is not built yet: run 'make install' first"; exit 1; }
	$(INSTANCE_DC) up -d
	@printf 'waiting for the instance to answer at %s ' '$(INSTANCE_URL)'
	@i=0; \
	while [ $$i -lt $(INSTANCE_WAIT) ]; do \
		if [ "$$(curl -s -o /dev/null -w '%{http_code}' --max-time 2 $(INSTANCE_URL)/ 2>/dev/null)" = "200" ]; then \
			echo ' ready'; \
			echo ''; \
			echo '  Your Eternia instance is running.'; \
			echo ''; \
			echo '  Open $(INSTANCE_URL) in your browser to use it.'; \
			echo '  Stop it with: make stop'; \
			echo ''; \
			exit 0; \
		fi; \
		if [ -z "$$($(INSTANCE_DC) ps -q --status running instance 2>/dev/null)" ]; then \
			echo ' failed'; \
			echo "the instance container stopped instead of serving $(INSTANCE_URL)"; \
			echo "its logs:"; \
			$(INSTANCE_DC) logs --tail 20 instance 2>&1 | sed 's/^/  /'; \
			exit 1; \
		fi; \
		printf '.'; \
		sleep 1; \
		i=$$((i + 1)); \
	done; \
	echo ' failed'; \
	echo "the instance did not answer at $(INSTANCE_URL) within $(INSTANCE_WAIT)s"; \
	echo "its logs:"; \
	$(INSTANCE_DC) logs --tail 20 instance 2>&1 | sed 's/^/  /'; \
	exit 1

.PHONY: stop
stop: ## Stop your instance
	$(INSTANCE_DC) down --remove-orphans
	@echo ''
	@echo '  Your instance is stopped. Nothing of it is listening.'
	@echo '  Your data is kept in deploy/data. Start again with: make run'
	@echo ''

# Not part of the three commands the owner learns: this is what you run when
# something looks wrong.
.PHONY: instance-status
instance-status: ## Say whether your instance is running, and where
	@if [ "$$(curl -s -o /dev/null -w '%{http_code}' --max-time 5 $(INSTANCE_URL)/ 2>/dev/null)" = "200" ]; then \
		echo "your instance is running, and answering at $(INSTANCE_URL)"; \
	else \
		echo "your instance is not running: start it with 'make run'"; \
		exit 1; \
	fi

# ── The shipped artefact ────────────────────────────────────────────────────

.PHONY: image
image: ## Build the instance image under its verification tag
	docker build -f docker/Dockerfile.instance -t eternia:local .
	@docker image inspect eternia:local >/dev/null

.PHONY: verify-repro
verify-repro: ## Build the binary twice from clean state and compare the hashes
	@sh scripts/verify_repro.sh

# ── Development ─────────────────────────────────────────────────────────────

.PHONY: setup
setup: ## Build the development image
	$(DC) build dev

.PHONY: test
test: ## Run every test
	$(DEV) cargo test

.PHONY: test-one
test-one: ## Run one specific test (T=name)
	@test -n "$(T)" || { echo "usage: make test-one T=test_name"; exit 2; }
	$(DEV) cargo test $(T) -- --nocapture

# Compose v5 removed `--network` from `docker compose run`, so a no-network run
# goes through `docker run` directly against the image Compose builds. The
# toolchain components rustfmt and clippy are in the image (docker/Dockerfile.dev)
# precisely so this works: without them rustup would try to fetch them and the
# run would die at toolchain sync before any test started.
.PHONY: test-offline
test-offline: ## Run one test target with no network at all (A=cargo args)
	@test -n "$(A)" || { echo "usage: make test-offline A='-p eternia-server --test pipeline_config'"; exit 2; }
	@$(DC) build -q dev >/dev/null
	@proj=$$(bash scripts/compose_project.sh .); \
	docker run --rm --network none --entrypoint cargo \
		-v "$$PWD":/work -v "$$proj"_cargo-registry:/cargo \
		-v "$$proj"_target-cache:/work/target -w /work \
		"$$proj"-dev:latest test $(A)

.PHONY: lint
lint: ## Clippy with warnings as errors
	$(DEV) cargo clippy --all-targets -- -D warnings

.PHONY: fmt
fmt: ## Apply formatting
	$(DEV) cargo fmt

.PHONY: fmt-check
fmt-check: ## Check formatting without modifying
	$(DEV) cargo fmt --check

.PHONY: check
check: fmt-check lint test web-test test-harness validate-tasks check-language check-adr-index check-install-path check-isolation check-design-tokens ## Everything that must pass before submitting

.PHONY: build
build: ## Build in release mode
	$(DEV) cargo build --release

.PHONY: shell
shell: ## Open a shell in the container
	$(DEV) bash

.PHONY: clean
clean: ## Remove build artifacts
	$(DEV) cargo clean

# ── Frontend ────────────────────────────────────────────────────────────────

.PHONY: web-install
web-install: ## Install the frontend dependencies from the lockfile
	$(WEB) npm ci

.PHONY: web-build
web-build: ## Build the frontend into web/dist
	$(WEB) npm run build

.PHONY: web-test
web-test: ## Run the whole frontend suite
	$(WEB) npm test

.PHONY: web-test-one
web-test-one: ## Run one frontend test by name (T=name)
	@test -n "$(T)" || { echo "usage: make web-test-one T=test_name"; exit 2; }
	$(WEB) ./run-one-test.sh $(T)

.PHONY: web-test-trace
web-test-trace: ## Run frontend tests matching a name (T=name) with the full failure output
	@test -n "$(T)" || { echo "usage: make web-test-trace T=test_name"; exit 2; }
	$(WEB) npx vitest run --testNamePattern $(T)

# ── Tasks ───────────────────────────────────────────────────────────────────

.PHONY: board
board: ## Task board grouped by state
	@$(TASKS) board

.PHONY: show
show: ## Task detail (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make show T=T-001"; exit 2; }
	@$(TASKS) show $(T)

.PHONY: verify
verify: ## Run a task's DoD verify commands (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make verify T=T-001"; exit 2; }
	@$(TASKS) verify $(T)

.PHONY: validate-tasks
validate-tasks: ## Check that the tasks comply with the schema
	@$(TASKS) validate

.PHONY: test-harness
test-harness: ## Tests of the task harness and the repository's checkers
	@python3 scripts/test_tasks.py
	@python3 scripts/test_check_design_tokens.py
	@python3 scripts/test_check_font_provenance.py

.PHONY: next-task
next-task: ## Next free task id
	@$(TASKS) next-task

.PHONY: now
now: ## Current date in the log format (never make dates up)
	@date -u +"%Y-%m-%dT%H:%M:%SZ"

# A note records something about a task without moving it: it is not a
# transition, so it never substitutes for a state change the work needs.
.PHONY: note
note: ## append a log note, no state change (T=T-NNN, A=agent, N="what happened")
	@test -n "$(T)" -a -n "$(A)" -a -n "$$TASK_NOTE" || { echo 'usage: make note T=T-001 A=implementer N="what happened"'; exit 2; }
	@$(TASKS) note $(T) $(A)

# State transitions. They record in the log and move the file with git mv.
.PHONY: ready start submit pass fail block unblock
# A note may contain newlines and quotes; a shell word cannot carry them.
# Exporting it keeps the text intact on its way to the script.
export TASK_NOTE = $(N)

ready: ## backlog -> ready (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make ready T=T-001"; exit 2; }
	@$(TASKS) ready $(T)

start: ## -> in-progress (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make start T=T-001"; exit 2; }
	@$(TASKS) start $(T)

submit: ## -> review (T=T-NNN, N="note")
	@test -n "$(T)" || { echo "usage: make submit T=T-001"; exit 2; }
	@$(TASKS) submit $(T)

pass: ## -> done (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make pass T=T-001"; exit 2; }
	@$(TASKS) pass $(T)

fail: ## -> ready with a reason (T=T-NNN, N="what fails")
	@test -n "$(T)" || { echo 'usage: make fail T=T-001 N="reason"'; exit 2; }
	@test -n "$$TASK_NOTE" || { echo 'fail needs a reason: N="what fails"'; exit 2; }
	@$(TASKS) fail $(T)

block: ## -> blocked with a reason (T=T-NNN, N="reason")
	@test -n "$(T)" || { echo 'usage: make block T=T-001 N="reason"'; exit 2; }
	@test -n "$$TASK_NOTE" || { echo 'block needs a reason: N="reason"'; exit 2; }
	@$(TASKS) block $(T)

unblock: ## blocked -> ready (T=T-NNN)
	@test -n "$(T)" || { echo "usage: make unblock T=T-001"; exit 2; }
	@$(TASKS) unblock $(T)

retire: ## -> retired, withdrawn unbuilt (T=T-NNN, N="what withdrew it")
	@test -n "$(T)" || { echo 'usage: make retire T=T-001 N="reason"'; exit 2; }
	@test -n "$$TASK_NOTE" || { echo 'retiring needs a reason: N="what withdrew it"'; exit 2; }
	@$(TASKS) retire $(T)

# ── Decisions (ADR) ─────────────────────────────────────────────────────────

.PHONY: adr
adr: ## List the decisions and their status
	@grep -H '^status:' docs/adr/[0-9]*.md | sed 's|docs/adr/||; s|\.md:status:|  |' | sort

.PHONY: check-adr-index
check-adr-index: ## The ADR index agrees with each ADR status
	@$(TASKS) check-adr-index

.PHONY: next-adr
next-adr: ## Next free ADR number
	@$(TASKS) next-adr

.PHONY: new-adr
new-adr: ## Create an ADR from the template (N=title-in-kebab-case)
	@test -n "$(N)" || { echo "usage: make new-adr N=title-in-kebab-case"; exit 2; }
	@num=$$($(TASKS) next-adr); \
	dest="docs/adr/$$num-$(N).md"; \
	cp docs/adr/template.md "$$dest"; \
	echo "created $$dest"; \
	echo "remember to add it to the index in docs/adr/README.md"

# ── Contest checks ──────────────────────────────────────────────────────────

.PHONY: check-license
check-license: ## Check the MIT license (contest rule 1)
	@test -f LICENSE || { echo "LICENSE is missing"; exit 1; }
	@grep -q 'MIT License' LICENSE || { echo "LICENSE is not MIT"; exit 1; }
	@grep -q 'license = "MIT"' Cargo.toml || { echo "Cargo.toml does not declare license MIT"; exit 1; }
	@echo "MIT license OK"

.PHONY: check-no-network
check-no-network: ## No crate but the server may depend on the network (ADR 0018)
	@offenders=""; \
	for manifest in crates/*/Cargo.toml; do \
		case "$$manifest" in crates/server/Cargo.toml) continue;; esac; \
		if grep -qE '^(reqwest|hyper|tokio-tungstenite|ureq|curl|axum|tonic|isahc|surf)[[:space:]]*=' "$$manifest"; then \
			offenders="$$offenders $$manifest"; \
		fi; \
	done; \
	if [ -n "$$offenders" ]; then \
		echo "network dependencies outside crates/server:$$offenders"; \
		echo "network capability lives only in the server crate (ADR 0018, ADR 0019)"; \
		exit 1; \
	fi
	@echo "no crate outside crates/server depends on the network OK"

.PHONY: audit
audit: ## Look for known vulnerabilities in the dependencies
	$(DEV) sh -c 'cargo install cargo-audit --locked 2>/dev/null; cargo audit'

.PHONY: check-language
check-language: ## Check that no Spanish text is left (ADR 0010)
	@python3 scripts/check_language.py

.PHONY: check-design-tokens
check-design-tokens: ## No styling value in the frontend outside the design tokens (ADR 0026)
	@python3 scripts/check_design_tokens.py

PINS ?= docs/design/pins.json

.PHONY: check-font-provenance
check-font-provenance: ## Re-download every vendored font and licence and compare (PINS=path; needs the network)
	$(DEV) python3 scripts/check_font_provenance.py $(PINS)

.PHONY: check-install-path
check-install-path: ## The owner's runtime base is pinned by digest (ADR 0022)
	@python3 scripts/check_install_path.py

.PHONY: rules
rules: check-license check-no-network check-install-path ## Check the contest rules that are already verifiable by command

# ── Mutation testing (ADR 0020) ─────────────────────────────────────────────

# The engine crates, the only ones this decision covers. P= selects one of
# them by its short name; with no P both are run.
MUTANTS_CRATES := core store
# Survivors are findings to triage, not a failure: cargo-mutants exits 2 when
# any mutant lives, and ADR 0020 makes that output rather than a red build.
MUTANTS_SURVIVORS_EXIT := 2
# The engine's tests run Argon2id, which is memory-hard by design, so each job
# needs real memory and oversubscribing the cores costs more in contention than
# it buys in parallelism.
MUTANTS_JOBS := 3
# Unoptimised Argon2id makes the suite ~30s instead of ~3s, and a mutation run
# pays that once per mutant. This profile buys the optimisation back without
# the release profile's `panic = "abort"`, which a test harness needs to
# unwind (Cargo.toml, [profile.mutants]).
MUTANTS_PROFILE := mutants
# Some mutations turn a bounded loop into an unbounded one (`i % GROUP` into
# `i + GROUP`), and only a timeout can resolve such a mutant. The bound has to
# stay clear of the real suite's time under `MUTANTS_JOBS` contention, or the
# baseline itself times out and the run reports nothing at all.
MUTANTS_TIMEOUT := 60

.PHONY: mutants
mutants: ## Mutation-test an engine crate (P=core|store, LIST=1 to only enumerate)
	@for p in $${P:-$(MUTANTS_CRATES)}; do \
		case " $(MUTANTS_CRATES) " in \
			*" $$p "*) ;; \
			*) echo "mutants: '$$p' is not an engine crate; expected one of: $(MUTANTS_CRATES)"; exit 2;; \
		esac; \
	done
	@for p in $${P:-$(MUTANTS_CRATES)}; do \
		echo "── cargo-mutants over crates/$$p ──"; \
		if [ -n "$(LIST)" ]; then \
			$(DEV) cargo mutants --package "eternia-$$p" --list --line-col true || exit $$?; \
		else \
			start=$$(date +%s); \
			mkdir -p "mutants-out/$$p"; \
			$(DEV) cargo mutants --package "eternia-$$p" --output "mutants-out/$$p" \
				--jobs $(MUTANTS_JOBS) --timeout $(MUTANTS_TIMEOUT) \
				--profile $(MUTANTS_PROFILE); \
			rc=$$?; \
			if [ $$rc -ne 0 ] && [ $$rc -ne $(MUTANTS_SURVIVORS_EXIT) ]; then exit $$rc; fi; \
			echo "crates/$$p: $$(wc -l < mutants-out/$$p/mutants.out/missed.txt | tr -d ' ') survivors, $$(( $$(date +%s) - start ))s wall clock"; \
		fi; \
	done

.PHONY: mutants-gate
mutants-gate: ## The enforced gate: every engine survivor is closed or accepted (ADR 0020)
	@rm -rf mutants-out
	@$(MAKE) --no-print-directory mutants
	@python3 scripts/check_mutants_gate.py

.PHONY: check-mutants-report
check-mutants-report: ## Every survivor of the last run carries a verdict (ADR 0020)
	@python3 scripts/check_mutants_report.py

.PHONY: check-mutants-accepted
check-mutants-accepted: ## docs/mutants-accepted.txt obeys ADR 0020's format and bound
	@python3 scripts/check_mutants_accepted.py
	@python3 scripts/check_mutants_sensitive_paths.py
	@python3 scripts/check_mutants_sensitive_line_drift.py

# The gate's own properties, checked without a mutation run: each plants a
# synthetic one in a temporary tree (ADR 0020).
.PHONY: check-mutants-gate
check-mutants-gate: ## The gate compares sets and is anchored on an absolute count
	@python3 scripts/check_mutants_gate_order_insensitive.py
	@python3 scripts/check_mutants_gate_truncation.py
	@python3 scripts/check_mutants_gate_crate_mismatch.py
	@python3 scripts/check_mutants_gate_not_in_check.py

# ── Isolation ───────────────────────────────────────────────────────────────

# The `.env` is what gives the new tree its own target-cache and cargo-registry
# volumes; without it Compose resolves it to `eternia` and it would build into
# the main tree's cache. The frontend is installed and built here because
# crates/server embeds web/dist (ADR 0019) and neither it nor node_modules is
# tracked, so a worktree without this step cannot compile the server at all.
.PHONY: worktree
worktree: ## Create an isolated worktree, ready to build (N=name)
	@test -n "$(N)" || { echo "usage: make worktree N=name"; exit 2; }
	@git worktree add "../eternia-$(N)" -b "$(N)"
	@echo "ETERNIA_PROJECT=eternia-$(N)" > "../eternia-$(N)/.env"
	@$(MAKE) --no-print-directory -C "../eternia-$(N)" web-install web-build
	@echo "worktree at ../eternia-$(N) (branch $(N), compose project eternia-$(N))"

.PHONY: worktree-list
worktree-list: ## List the active worktrees
	@git worktree list

# The project name is read while the `.env` still exists, because nothing can
# recover it afterwards. Then the removal is attempted FIRST and everything
# destructive hangs off its success: when `git worktree remove` refuses on
# uncommitted work, the tree keeps its `.env` and its caches, and this target
# fails. Deleting the `.env` ahead of the removal would leave a surviving tree
# resolving to `eternia` again, sharing the main tree's cache. Files written
# from a container are root-owned and would make git fail part-way through the
# removal, so the tree is handed back to the user first.
.PHONY: worktree-clean
worktree-clean: ## Remove a worktree and the Docker images and volumes it built (N=name)
	@test -n "$(N)" || { echo "usage: make worktree-clean N=name"; exit 2; }
	@project=$$(bash scripts/compose_project.sh "../eternia-$(N)"); \
	bash scripts/reclaim_worktree.sh "../eternia-$(N)" || exit 1; \
	git worktree remove "../eternia-$(N)" || { \
		echo "worktree $(N) was not removed; its .env and caches are untouched" >&2; \
		exit 1; \
	}; \
	echo "worktree $(N) removed"; \
	bash scripts/compose_down_isolated.sh "$$project" || { \
		echo "worktree $(N) was removed, but some of its volumes were not" >&2; \
		exit 1; \
	}; \
	echo "docker images and cache volumes for $$project removed"

.PHONY: docker-stray
docker-stray: ## List this project's Docker images and volumes with no live worktree
	@scripts/docker_stray.sh

# In `make check` because the isolation it proves is what every mutation probe
# in a scratch worktree rests on (ADR 0013): a shared build cache can let a
# probe report a pass for code that would fail if rebuilt. Each check creates
# its own throwaway worktree and volumes and removes only those.
.PHONY: check-isolation
check-isolation: ## A worktree has its own build cache, and cleanup finds it
	@bash scripts/check_worktree_cache_isolation.sh
	@bash scripts/check_worktree_project_name.sh
	@bash scripts/check_committed_compose_isolates.sh
	@bash scripts/check_compose_down_guarded.sh
	@bash scripts/check_docker_stray_anchoring.sh
	@bash scripts/check_docker_stray_live_worktree.sh
	@bash scripts/check_docker_stray_dead_worktree.sh
	@bash scripts/check_docker_stray_images_only.sh
	@bash scripts/check_worktree_clean_removes_volumes.sh
	@bash scripts/check_worktree_clean_refusal.sh

# ── GitHub ──────────────────────────────────────────────────────────────────

.PHONY: pr
pr: ## Open a PR for the current branch (N="title")
	@test -n "$(N)" || { echo 'usage: make pr N="PR title"'; exit 2; }
	gh pr create --title "$(N)" --fill

.PHONY: pr-status
pr-status: ## Status of the open PRs
	gh pr status

.PHONY: ci
ci: ## Status of the latest CI run
	gh run list --limit 5

.PHONY: docs-pdf
docs-pdf: ## Rebuild the PDF editions of the Spanish documentation
	@command -v pdftotext >/dev/null || echo "note: pdftotext not found, cannot verify output"
	@echo "Regenerate from docs/*.html via the PDF tooling, then verify with:"
	@echo "  pdftotext docs/guia-usuario.pdf - | head -40"
