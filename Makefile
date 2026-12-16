# ARA 843 — Motion Graphics
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara843 demo

serve: build
	./bin/ara843 serve

grafico: build
	./bin/ara843 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara843 grafico /tmp/grafico-843.svg
	diff assets/grafico.svg /tmp/grafico-843.svg
	./bin/ara843 gerar exemplo/cena.json --svg /tmp/cena-843.svg --spec /tmp/cena-843.json

clean:
	cargo clean
