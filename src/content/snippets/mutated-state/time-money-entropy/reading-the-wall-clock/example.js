// IMPURE: result depends on the wall clock
function greeting() {
  return new Date().getHours() < 12 ? "Good morning" : "Good evening";
}

// PURE: inject the hour; same input, same output, every time
const greet = (hour) =>
  hour < 12 ? "Good morning" : "Good evening";