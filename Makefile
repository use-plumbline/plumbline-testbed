.PHONY: test lint score record report

# Everything here works offline once dependencies are fetched. For Python:
#   python -m pip install -r runner/requirements-dev.txt

test: ## The contracts' own tests, then the runner's
	cargo test --workspace --locked
	cd runner && python -m pytest -q

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cd runner && python -m ruff check . && python -m ruff format --check .

# Scores the recorded output, or a binary: make score PLUMBLINE=path/to/plumbline
score:
	PYTHONPATH=runner/src python -m testbed score $(if $(PLUMBLINE),--plumbline $(PLUMBLINE))

# Rewrites the recording. PLUMBLINE must be built from the commit in plumbline.pin.
record:
	PYTHONPATH=runner/src python -m testbed record --plumbline $(PLUMBLINE)

# Writes docs/recall-run.md from the labels and the recording.
report:
	PYTHONPATH=runner/src python -m testbed report
