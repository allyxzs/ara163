# ARA 163 — Organização Pessoal
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara163 demo

serve: build
	./bin/ara163 serve

grafico: build
	./bin/ara163 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara163 grafico /tmp/ara163-grafico-check.svg
	diff assets/grafico.svg /tmp/ara163-grafico-check.svg
	./bin/ara163 demo > /dev/null
	./bin/ara163 organizar exemplo/caixa.json > /dev/null

clean:
	cargo clean
