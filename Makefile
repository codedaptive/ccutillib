CARGO ?= cargo
TIER = $(or $(strip $(GROUP)),$(filter unit integration all,$(CLASS)),unit)
.PHONY: check clippy test-one test

kind_args = $(if $(filter unit,$(1)),--lib,$(if $(filter integration,$(1)),--test *,$(if $(filter all,$(1)),--lib --test *,BAD)))

define run_counted
	@set -f; args="$(2)"; case "$$args" in *BAD*) echo "$(1): unknown tier, use unit, integration or all"; exit 2 ;; esac; \
	out=$$($(CARGO) test --offline $$args $(CARGO_TEST_ARGS) 2>&1); rc=$$?; printf '%s\n' "$$out"; \
	[ $$rc -eq 0 ] || exit $$rc; \
	n=$$(printf '%s\n' "$$out" | sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' | awk '{s+=$$1} END {print s+0}'); \
	[ "$$n" -gt 0 ] || { echo "$(1): no test ran"; exit 1; }; \
	echo "$(1): $$n passed"
endef

check:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

clippy: check

test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in .|crates|crates/|crates/*) ;; *) echo "test-one: DIR must be ., crates or crates/<crate>"; exit 2 ;; esac
	$(call run_counted,test-one,$(if $(filter . crates crates/,$(DIR)),--workspace,-p $(word 2,$(subst /, ,$(DIR)))) $(call kind_args,$(TIER)))

test:
	$(call run_counted,test,--workspace $(call kind_args,$(TIER)))
