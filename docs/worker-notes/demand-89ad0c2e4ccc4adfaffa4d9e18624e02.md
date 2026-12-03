I will resolve the retained PyO3 lint finding without changing the task plan.
I will inspect repository rules and the current implementation before editing.
I will run focused checks and the declared project gate, preserving API acceptance criteria.
Reproduced the exact review failure: geometry.rs adds two cast lint expectations absent from the baseline. I will remove the cast and expectations while retaining validated side-count behavior.
