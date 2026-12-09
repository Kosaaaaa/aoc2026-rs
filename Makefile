.DEFAULT_GOAL := help
.PHONY: help new input build run test test-one fmt fmt-check clippy typos shear deny check tools hooks clean

DAY ?=
T ?=

prettier := npx prettier@3.9.0

cargo_deny_version := 0.20.2
cargo_nextest_version := 0.9.143
cargo_shear_version := 1.13.4
taplo_version := 0.10.0
typos_version := 1.49.0

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-11s %s\n", $$1, $$2}'

new: ## Create src/bin/dayDAY.rs from the day00 template and download its input, e.g. make new DAY=01
	@scripts/aoc-input.sh --new '$(DAY)'

input: ## Download the puzzle input of DAY to inputs/dayDAY.txt, unless it is cached, e.g. make input DAY=01
	@scripts/aoc-input.sh '$(DAY)'

build: ## Build every binary with the dev profile
	cargo build --bins

run: ## Run the puzzle of DAY on inputs/dayDAY.txt, e.g. make run DAY=01
	$(if $(DAY),,$(error Set DAY, e.g. make run DAY=01))
	cargo run --release --bin day$(DAY) < inputs/day$(DAY).txt

test: ## Run all tests
	cargo nextest run

test-one: ## Run the tests of binary T, or else the tests whose name contains T, e.g. make test-one T=day01
	$(if $(T),,$(error Set T, e.g. make test-one T=day01))
	cargo nextest run $(if $(wildcard src/bin/$(T).rs),--bin '$(T)',-E 'test($(T))')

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

check: fmt-check clippy typos shear deny ## Run every check, then the tests
	cargo nextest run --workspace --locked --profile ci --cargo-profile fast-build

tools: ## Install the tools that the checks use, at pinned versions
	cargo install --locked cargo-nextest@$(cargo_nextest_version)
	cargo install --locked cargo-deny@$(cargo_deny_version)
	cargo install --locked cargo-shear@$(cargo_shear_version)
	cargo install --locked taplo-cli@$(taplo_version)
	cargo install --locked typos-cli@$(typos_version)

hooks: ## Install the prek git hooks
	prek install

clean: ## Delete the target directory
	cargo clean
