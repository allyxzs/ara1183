.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1183 demo
serve: build
	./bin/ara1183 serve
grafico: build
	./bin/ara1183 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1183 grafico /tmp/ara1183-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1183-grafico-check.svg
	./bin/ara1183 demo > /dev/null
	./bin/ara1183 analyze exemplo/dados.json > /dev/null
clean:
	cargo clean
