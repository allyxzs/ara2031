.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2031 demo
serve: build
	./bin/ara2031 serve
grafico: build
	./bin/ara2031 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2031 grafico /tmp/ara2031-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2031-grafico-check.svg
	./bin/ara2031 demo > /dev/null
	./bin/ara2031 plan exemplo/route.json > /dev/null
clean:
	cargo clean
