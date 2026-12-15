# ARA 903 — Grafos de Conhecimento
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara903 demo

grafico: build
	./bin/ara903 grafico assets/grafico.svg

serve: build
	./bin/ara903 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara903 grafico /tmp/grafico-903.svg
	diff assets/grafico.svg /tmp/grafico-903.svg

clean:
	cargo clean
