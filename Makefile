# ARA 775 — Scanner de Containers
.PHONY: build test demo scan serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara775 demo

scan: build
	./bin/ara775 scan exemplo/imagem.json || test $$? -eq 1

serve: build
	./bin/ara775 serve

grafico: build
	./bin/ara775 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara775 grafico /tmp/grafico-775.svg
	diff assets/grafico.svg /tmp/grafico-775.svg
	./bin/ara775 demo > /dev/null
	./bin/ara775 scan exemplo/imagem.json || test $$? -eq 1

clean:
	cargo clean
