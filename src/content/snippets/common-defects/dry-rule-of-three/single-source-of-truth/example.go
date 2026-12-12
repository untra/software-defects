// SMELL: the same rule compiled in three files, subtly drifted
var reA = regexp.MustCompile(`^\d{3}-\d{4}$`)
var reB = regexp.MustCompile(`^\d{3}-\d{3}$`)  // typo, drifted

// RIGHT: one exported pattern, defined once
var PhoneRE = regexp.MustCompile(`^\d{3}-\d{4}$`)