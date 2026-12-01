.DEFAULT_GOAL := help
.PHONY: help build run test test-one fmt fmt-check clippy typos shear deny check tools hooks clean

DAY ?=
T ?=

prettier := npx prettier@3.9.0

ci_version = $(call ci_version_once,$(1),$(shell sed -n 's/^  $(1): \([0-9][0-9A-Za-z.+-]*\)$$/\1/p' .github/workflows/ci.yml))
ci_version_once = $(if $(filter 1,$(words $(2))),$(2),$(error $(1) not found exactly once in .github/workflows/ci.yml))

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-11s %s\n", $$1, $$2}'

build: ## Build every binary with the dev profile
	cargo build --bins

run: ## Run the puzzle of DAY on inputs/dayDAY.txt, e.g. make run DAY=01
	$(if $(DAY),,$(error Set DAY, e.g. make run DAY=01))
	cargo run --release --bin day$(DAY) < inputs/day$(DAY).txt

test: ## Run all tests
	cargo nextest run --no-tests=pass

test-one: ## Run the tests whose name matches T
	$(if $(T),,$(error Set T, e.g. make test-one T=day01))
	cargo nextest run -E 'test($(T))'

fmt: ## Format Rust, TOML, Markdown, YAML, and JSON files
	cargo fmt --all
	taplo fmt
	$(prettier) --write .

fmt-check: ## Check formatting (fixes TOML, Markdown, YAML, and JSON files in place)
	cargo fmt --all --check
	taplo fmt --check || { taplo fmt && false; }
	$(prettier) --check . || { $(prettier) --write . && false; }

clippy: ## Lint with clippy, warnings are errors
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

typos: ## Check spelling
	typos

shear: ## Check for unused dependencies
	cargo shear --deny-warnings

deny: ## Check licenses, sources, and bans of dependencies
	cargo deny --all-features check licenses sources bans

check: fmt-check clippy typos shear deny ## Run the CI checks except zizmor, then the tests the way CI does
	cargo nextest run --workspace --locked --profile ci --cargo-profile fast-build --no-tests=pass

tools: ## Install the tools that CI uses, at the versions that CI pins
	cargo install --locked cargo-nextest@$(call ci_version,CARGO_NEXTEST_VERSION)
	cargo install --locked cargo-deny@$(call ci_version,CARGO_DENY_VERSION)
	cargo install --locked cargo-shear@$(call ci_version,CARGO_SHEAR_VERSION)
	cargo install --locked taplo-cli@$(call ci_version,TAPLO_VERSION)
	cargo install --locked typos-cli@$(call ci_version,TYPOS_VERSION)

hooks: ## Install the prek git hooks
	prek install

clean: ## Delete the target directory
	cargo clean
