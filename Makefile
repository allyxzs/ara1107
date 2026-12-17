.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1107 demo
serve: build
	./bin/ara1107 serve
grafico: build
	./bin/ara1107 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1107 grafico /tmp/ara1107-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1107-grafico-check.svg
	./bin/ara1107 demo > /dev/null
	./bin/ara1107 diary exemplo/diario.json > /dev/null
clean:
	cargo clean
