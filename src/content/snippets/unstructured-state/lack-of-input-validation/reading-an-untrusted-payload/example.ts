// WRONG: cast the JSON and pray
const user = JSON.parse(body) as User;   // a cast checks nothing
sendEmail(user.email.toLowerCase());     // crashes if email is missing

// RIGHT: parse, don't validate -- a schema returns a typed value
const user = UserSchema.parse(JSON.parse(body));  // throws on bad shape
sendEmail(user.email.toLowerCase());