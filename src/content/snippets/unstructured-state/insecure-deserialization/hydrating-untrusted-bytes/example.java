// DANGER: readObject rebuilds any serializable type on the classpath
ObjectInputStream in = new ObjectInputStream(socket.getInputStream());
Object o = in.readObject();        // gadget chains -> RCE

// RIGHT: don't deserialize untrusted native streams.
// Use a data format with a known target type:
ObjectMapper m = new ObjectMapper();
m.activateDefaultTyping(...);      // <- do NOT; this re-opens the hole
Order order = m.readValue(json, Order.class);   // fixed target type