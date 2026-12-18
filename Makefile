.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1595 demo
serve: build
	./bin/ara1595 serve
grafico: build
	./bin/ara1595 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1595 grafico /tmp/ara1595-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1595-grafico-check.svg
	./bin/ara1595 demo > /dev/null
	./bin/ara1595 chronology exemplo/dados.json > /dev/null
clean:
	cargo clean
