.PHONY: build-upstream
build-upstream:
	cargo build -p upstream-server

.PHONY: run-upstream
run-upstream: data/flight_schedule.csv
	cargo run -p upstream-server

data/flight_schedule.csv:
	mkdir -p data
	wget https://download.skyshark.org/flight_schedule.csv -O$@

.PHONY: load-test-upstream
load-test-upstream: data/flight_schedule.csv
	cargo run -p load-test -- --url http://127.0.0.1:3000/flight_schedule.csv --total $${TOTAL:-12}; \
