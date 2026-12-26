SHELL := /bin/bash
.DEFAULT_GOAL := help

##> TEST=paths     test: files or directories to run instead of the whole helper suite
##> FILES=paths    comment-density: files to measure instead of the uncommitted changes

CARGO := env -u all_proxy -u ALL_PROXY CARGO_INCREMENTAL=0 cargo
GPUI_MANIFEST := gpui/Cargo.toml
HELPER_MANIFEST := services/helper/Cargo.toml
COMMENT_FILES = $(or $(FILES),$(shell git diff HEAD --name-only --diff-filter=d; git ls-files --others --exclude-standard))

.PHONY: help build run rust-check fmt fmt-check test doctor hooks worktrees site \
	comment-density hooks-test clean

help: ## List every target and variable
	@awk 'BEGIN { FS = ":.*## " } \
		/^##@ / { printf "\n%s\n", substr($$0, 5) } \
		/^[a-z0-9-]+:.*## / { printf "  %-18s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)
	@printf '\nVariables\n'
	@sed -n 's/^##> /  /p' $(MAKEFILE_LIST)

##@ Build

build: ## cargo build --release of the gpui application
	$(CARGO) build --release --manifest-path $(GPUI_MANIFEST)

run: ## Run the debug build against the controller in MEOW_ENDPOINT
	$(CARGO) run --manifest-path $(GPUI_MANIFEST)

##@ Check

rust-check: ## Format check and test every Rust crate, as CI does
	$(CARGO) fmt --manifest-path $(GPUI_MANIFEST) -- --check
	$(CARGO) fmt --manifest-path $(HELPER_MANIFEST) -- --check
	$(CARGO) test --manifest-path $(HELPER_MANIFEST)

fmt: ## Format the Rust sources in place
	$(CARGO) fmt --manifest-path $(GPUI_MANIFEST)
	$(CARGO) fmt --manifest-path $(HELPER_MANIFEST)

fmt-check: ## Fail on unformatted Rust sources
	$(CARGO) fmt --manifest-path $(GPUI_MANIFEST) -- --check
	$(CARGO) fmt --manifest-path $(HELPER_MANIFEST) -- --check

test: ## cargo test of the helper crate; TEST=paths to filter
	$(CARGO) test --manifest-path $(HELPER_MANIFEST) $(if $(TEST),--test $(TEST),)

comment-density: ## Hold uncommitted changes, or FILES=paths, to the comment cap
	@files='$(strip $(COMMENT_FILES))'; \
	if [ -z "$$files" ]; then echo 'comment-density: nothing to measure'; \
	else tool/hooks/comment_density.sh $$files; fi

hooks-test: ## Test the git hook scripts in tool/hooks
	bash tool/hooks/test.sh

##@ Environment

doctor: ## Report missing toolchains for the Rust build
	bash tool/doctor.sh

hooks: ## Install the pre-commit and commit-msg git hooks
	pre-commit install --hook-type pre-commit --hook-type commit-msg

worktrees: ## List worktrees with their owner tool and dirty state
	bash tool/worktrees.sh list

site: ## Build the website into build/site
	bash tool/build_site.sh

##@ Clean

clean: ## Remove the gpui build directory
	$(CARGO) clean --manifest-path $(GPUI_MANIFEST)
