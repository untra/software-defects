// WRONG: a catastrophic-backtracking regex on unbounded input
const re = /^(a+)+$/;
re.test("aaaaaaaaaaaaaaaaaaaaaaaa!");   // hangs the event loop (ReDoS)

// RIGHT: bound the input first, then use a linear matcher
if (input.length > 256) throw new Error("too long");
const re = /^a+$/;