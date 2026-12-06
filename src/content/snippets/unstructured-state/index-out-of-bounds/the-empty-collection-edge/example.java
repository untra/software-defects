// WRONG: assumes the stream produced something
String first = names.stream().findFirst().get();   // NoSuchElementException

// RIGHT: Optional forces you to handle the empty case
String first = names.stream().findFirst().orElse("(none)");