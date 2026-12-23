Run notes: review findings were gate clippy cast_precision_loss (fixed in 2ff4e485) and ruff E501 at tools/matlab/gen_mex.py:141.
Fix: split the long f-string line in gen_mex.py; generated output is unchanged.
Checked with ruff E501 on that file; the full gate is run by the service.
