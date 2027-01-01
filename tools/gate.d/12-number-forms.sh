step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sections-wasm
node --test wasm/tests/number_forms.mjs
