// SMELL: the same validation, copied and drifting apart
if (!email.includes("@") || email.length > 254) reject(email);
// ...200 lines later...
if (!addr.includes("@") || addr.length > 255) reject(addr);  // 254? 255?

// RIGHT: one source of truth
const isValidEmail = (e) => e.includes("@") && e.length <= 254;
if (!isValidEmail(email)) reject(email);