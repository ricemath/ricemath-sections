Read the repository plan and rules, then inspect the seven assigned lint sites and their baseline entries.
Apply narrow refactors that preserve public signatures, arithmetic order, and native float rounding.
Retain the owner-authorized f64-to-f32 exception and validate focused tests, lint checks, and the full project gate.
Baseline clippy passed; removed broad exceptions to expose the assigned diagnostics before implementing the fixes.
