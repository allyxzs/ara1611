.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1611 demo
grafico: build
	./bin/ara1611 grafico assets/grafico.svg
serve: build
	./bin/ara1611 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1611 grafico /tmp/ara1611-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1611-grafico-check.svg
	./bin/ara1611 demo > /dev/null
	./bin/ara1611 calculate exemplo/input.json > /dev/null
clean:
	cargo clean
