// SMELL: the error is swallowed; the program limps on corrupt
let user;
try {
  user = JSON.parse(body);
} catch (e) { /* ignore */ }     // user is undefined, used later

// RIGHT: handle it, or fail loudly -- never swallow
try {
  user = JSON.parse(body);
} catch (e) {
  return res.status(400).json({ error: "invalid body" });
}