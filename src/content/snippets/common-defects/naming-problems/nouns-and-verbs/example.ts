// SMELL: a class named like an action, a method named like a thing
class DoValidation {                 // a class is a noun, not a verb
  result(u: User): boolean { return u.age >= 18 }   // method should be a verb
}

// RIGHT: noun-phrase type, verb-phrase method, boolean as a question
class AgePolicy {
  isAdult(u: User): boolean { return u.age >= 18 }
}