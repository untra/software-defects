// strictNullChecks turns a runtime crash into a red squiggle
interface User { name: string; age?: number; }

function birthday(u: User): number {
  return u.age + 1;   // compile error: 'u.age' is possibly undefined
}

// RIGHT: the compiler forces you to handle absence
function birthday(u: User): number {
  return (u.age ?? 0) + 1;
}