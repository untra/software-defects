// Nullability is in the type system: String vs String?
fun greet(name: String) = "Hi, $name"

val maybe: String? = lookup()
greet(maybe)          // compile error: String? where String expected

// RIGHT: the safe call / elvis operator handle the null
greet(maybe ?: "stranger")