.PHONY: specs specs-wip serve-book

serve-book:
	cd book && mdbook serve --open

specs:
	cargo test --test features -- -vvv --fail-fast

specs-wip:
	cargo test --test features -- -t @wip --fail-fast
#	cargo test --test features -- -vvv -t @wip --fail-fast

agent-mini-8080:
	ANTHROPIC_BASE_URL=http://localhost:8080 MSWEA_COST_TRACKING=ignore_errors mini --yolo --cost-limit 0 -c mini.yaml -c model.model_kwargs.api_base=http://localhost:8080
