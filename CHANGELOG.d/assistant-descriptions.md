# Descriptions of each function for assistants

- `docs/assistant/functions.json` describes each plain public function of the Python package: summary, other names, units, example and source. `docs/assistant/questions.tsv` holds questions that the word search must answer.
- `tools/check_assistant.py` checks the entries, runs the examples and the questions, and `--write` makes `python/pyrmathsections/assistant.json`, which the wheel carries.
