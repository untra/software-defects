// WRONG: copy every field from the request onto the record
Object.assign(user, req.body);   // req.body.role = "admin" sticks
await user.save();

// RIGHT: pick only the fields you mean to accept
const { name, email } = req.body;
Object.assign(user, { name, email });   // role is untouched