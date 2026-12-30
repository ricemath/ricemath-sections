# Gate scope for reviews

- A review that names its base commit in SKYBUILD_REVIEW_BASE now runs only the gate steps of the languages that the change touches. A failing step of that shorter gate sends the review to the whole gate. The merge gate is unchanged.
