# Interfaz única de comandos del proyecto.
# Si necesitas un comando que no está aquí, añádelo en vez de improvisarlo.

DC      := docker compose
DEV     := $(DC) run --rm dev
TASKS   := python3 scripts/tasks.py

.DEFAULT_GOAL := help

# ── Ayuda ───────────────────────────────────────────────────────────────────

.PHONY: help
help: ## Muestra esta ayuda
	@echo ''
	@echo '  Eternia — comandos disponibles'
	@echo ''
	@awk 'BEGIN {FS = ":.*##"} \
		/^# ──/ { gsub(/^# ── | ─*$$/, "", $$0); printf "\n  \033[1m%s\033[0m\n", $$0 } \
		/^[a-zA-Z0-9_-]+:.*?##/ { printf "    \033[36m%-22s\033[0m %s\n", $$1, $$2 }' \
		$(MAKEFILE_LIST)
	@echo ''

# ── Desarrollo ──────────────────────────────────────────────────────────────

.PHONY: setup
setup: ## Construye la imagen de desarrollo
	$(DC) build dev

.PHONY: test
test: ## Ejecuta todos los tests
	$(DEV) cargo test

.PHONY: test-one
test-one: ## Ejecuta un test concreto (T=nombre)
	@test -n "$(T)" || { echo "uso: make test-one T=nombre_del_test"; exit 2; }
	$(DEV) cargo test $(T) -- --nocapture

.PHONY: lint
lint: ## Clippy con warnings como errores
	$(DEV) cargo clippy --all-targets -- -D warnings

.PHONY: fmt
fmt: ## Aplica formato
	$(DEV) cargo fmt

.PHONY: fmt-check
fmt-check: ## Comprueba el formato sin modificar
	$(DEV) cargo fmt --check

.PHONY: check
check: fmt-check lint test test-harness validate-tasks check-language ## Todo lo que debe pasar antes de entregar

.PHONY: build
build: ## Compila en modo release
	$(DEV) cargo build --release

.PHONY: shell
shell: ## Abre una shell en el contenedor
	$(DEV) bash

.PHONY: clean
clean: ## Borra artefactos de compilación
	$(DEV) cargo clean

# ── Tareas ──────────────────────────────────────────────────────────────────

.PHONY: board
board: ## Panel de tareas por estado
	@$(TASKS) board

.PHONY: show
show: ## Detalle de una tarea (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make show T=T-001"; exit 2; }
	@$(TASKS) show $(T)

.PHONY: verify
verify: ## Ejecuta los verify del DoD de una tarea (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make verify T=T-001"; exit 2; }
	@$(TASKS) verify $(T)

.PHONY: validate-tasks
validate-tasks: ## Comprueba que las tareas cumplen el esquema
	@$(TASKS) validate

.PHONY: test-harness
test-harness: ## Tests del propio arnés de tareas
	@python3 scripts/test_tasks.py

.PHONY: next-task
next-task: ## Siguiente id de tarea libre
	@$(TASKS) next-task

.PHONY: now
now: ## Fecha actual en el formato del log (no inventes fechas a mano)
	@date -u +"%Y-%m-%dT%H:%M:%SZ"

# Transiciones de estado. Registran en el log y mueven con git mv.
.PHONY: ready start submit pass fail block unblock
ready: ## backlog -> ready (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make ready T=T-001"; exit 2; }
	@$(TASKS) ready $(T) "$(N)"

start: ## -> in-progress (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make start T=T-001"; exit 2; }
	@$(TASKS) start $(T)

submit: ## -> review (T=T-NNN, N="nota")
	@test -n "$(T)" || { echo "uso: make submit T=T-001"; exit 2; }
	@$(TASKS) submit $(T) "$(N)"

pass: ## -> done (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make pass T=T-001"; exit 2; }
	@$(TASKS) pass $(T) "$(N)"

fail: ## -> ready con motivo (T=T-NNN, N="qué falla")
	@test -n "$(T)" || { echo 'uso: make fail T=T-001 N="motivo"'; exit 2; }
	@$(TASKS) fail $(T) "$(N)"

block: ## -> blocked con motivo (T=T-NNN, N="motivo")
	@test -n "$(T)" || { echo 'uso: make block T=T-001 N="motivo"'; exit 2; }
	@$(TASKS) block $(T) "$(N)"

unblock: ## blocked -> ready (T=T-NNN)
	@test -n "$(T)" || { echo "uso: make unblock T=T-001"; exit 2; }
	@$(TASKS) unblock $(T) "$(N)"

# ── Decisiones (ADR) ────────────────────────────────────────────────────────

.PHONY: adr
adr: ## Lista las decisiones y su estado
	@grep -H '^status:' docs/adr/[0-9]*.md | sed 's|docs/adr/||; s|\.md:status:|  |' | sort

.PHONY: next-adr
next-adr: ## Siguiente número de ADR libre
	@$(TASKS) next-adr

.PHONY: new-adr
new-adr: ## Crea un ADR desde la plantilla (N=titulo-en-kebab-case)
	@test -n "$(N)" || { echo "uso: make new-adr N=titulo-en-kebab-case"; exit 2; }
	@num=$$($(TASKS) next-adr); \
	dest="docs/adr/$$num-$(N).md"; \
	cp docs/adr/template.md "$$dest"; \
	echo "creado $$dest"; \
	echo "recuerda añadirlo al índice en docs/adr/README.md"

# ── Comprobaciones del concurso ─────────────────────────────────────────────

.PHONY: check-license
check-license: ## Comprueba la licencia MIT (regla 1 del concurso)
	@test -f LICENSE || { echo "falta LICENSE"; exit 1; }
	@grep -q 'MIT License' LICENSE || { echo "LICENSE no es MIT"; exit 1; }
	@grep -q 'license = "MIT"' Cargo.toml || { echo "Cargo.toml sin license MIT"; exit 1; }
	@echo "licencia MIT OK"

.PHONY: check-no-network
check-no-network: ## Comprueba que el núcleo no tiene dependencias de red (ADR 0007)
	@if grep -qE '^(reqwest|hyper|tokio-tungstenite|ureq|curl)' crates/core/Cargo.toml; then \
		echo "el núcleo tiene dependencias de red: viola el ADR 0007"; exit 1; \
	fi
	@echo "núcleo sin dependencias de red OK"

.PHONY: audit
audit: ## Busca vulnerabilidades conocidas en las dependencias
	$(DEV) sh -c 'cargo install cargo-audit --locked 2>/dev/null; cargo audit'

.PHONY: check-language
check-language: ## Comprueba que no queda texto en castellano (ADR 0010)
	@python3 scripts/check_language.py

.PHONY: rules
rules: check-license check-no-network ## Comprueba las reglas del concurso que ya son verificables

# ── Aislamiento ──────────────────────────────────────────────────────────────

.PHONY: worktree
worktree: ## Crea un worktree aislado (N=nombre)
	@test -n "$(N)" || { echo "uso: make worktree N=nombre"; exit 2; }
	@git worktree add "../cryptografree-$(N)" -b "$(N)" && 	 echo "worktree en ../cryptografree-$(N) (rama $(N))"

.PHONY: worktree-list
worktree-list: ## Lista los worktrees activos
	@git worktree list

.PHONY: worktree-clean
worktree-clean: ## Elimina un worktree (N=nombre)
	@test -n "$(N)" || { echo "uso: make worktree-clean N=nombre"; exit 2; }
	@git worktree remove "../cryptografree-$(N)" && echo "worktree $(N) eliminado"

# ── GitHub ──────────────────────────────────────────────────────────────────

.PHONY: pr
pr: ## Abre un PR de la rama actual (N="título")
	@test -n "$(N)" || { echo 'uso: make pr N="título del PR"'; exit 2; }
	gh pr create --title "$(N)" --fill

.PHONY: pr-status
pr-status: ## Estado de los PR abiertos
	gh pr status

.PHONY: ci
ci: ## Estado de la última ejecución de CI
	gh run list --limit 5
