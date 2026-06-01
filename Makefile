# weaveffi-whisper-everywhere — one IDL, one native core, four runtimes.
#
# Typical first run:
#   make setup            # fetch a model + build core + bindings + addon
#   make node-smoke       # prove the pipeline (Node N-API)
#   make dart-smoke       # prove the pipeline (Dart FFI)
#
# Then launch an app: make run-flutter | run-rn | run-ns

ROOT := $(shell pwd)
MODEL ?= tiny.en
MODEL_FILE := $(ROOT)/models/ggml-$(MODEL).bin
WAV := $(ROOT)/assets/jfk.wav
LIB := $(ROOT)/rust/target/release/libweaveffi.dylib

.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

.PHONY: setup
setup: model core bindings addon ## Fetch model + build core + regen bindings + build addon

.PHONY: model
model: ## Download a ggml model ($(MODEL)) + sample audio
	./scripts/fetch-model.sh $(MODEL)

.PHONY: core
core: ## Build the native core (libweaveffi.{dylib,so,dll})
	./scripts/build-core.sh

.PHONY: bindings
bindings: ## Regenerate all WeaveFFI bindings from idl/whisper.yml
	./scripts/gen-bindings.sh

.PHONY: addon
addon: ## Build + stage the N-API addon into packages/whisper-weave-node
	./scripts/build-node-addon.sh

.PHONY: node-smoke
node-smoke: ## Transcribe jfk.wav through the Node N-API path
	cd packages/whisper-weave-node && node smoke.mjs $(MODEL_FILE) $(WAV)

.PHONY: dart-smoke
dart-smoke: ## Transcribe jfk.wav through the Dart FFI path (no Flutter build)
	cd tools/dart-smoke && dart pub get >/dev/null && \
		WEAVEFFI_LIBRARY=$(LIB) dart run bin/smoke.dart $(MODEL_FILE) $(WAV)

.PHONY: rust-smoke
rust-smoke: ## Transcribe jfk.wav by calling the C ABI directly from Rust
	cd rust && cargo run -q -p whisper-core --example transcribe -- $(MODEL_FILE) $(WAV) en

.PHONY: run-flutter
run-flutter: ## Run the Flutter app on macOS desktop (loads the host dylib)
	cd apps/flutter && flutter pub get && \
		WEAVEFFI_LIBRARY=$(LIB) WHISPER_MODEL=$(MODEL_FILE) flutter run -d macos

.PHONY: run-rn
run-rn: ## Start the React Native (Expo) dev server (see app README for device builds)
	cd apps/react-native && npm install && npx expo start

.PHONY: run-ns
run-ns: ## Run the NativeScript app (see app README for native build prerequisites)
	cd apps/nativescript && npm install && ns run ios

.PHONY: clean
clean: ## Remove build artifacts (keeps models + generated bindings)
	rm -rf dist
	cd rust && cargo clean
	rm -rf packages/whisper-weave-node/native packages/whisper-weave-node/build
