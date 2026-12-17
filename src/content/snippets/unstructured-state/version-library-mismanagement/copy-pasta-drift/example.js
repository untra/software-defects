// service-a: the original, later patched for a leap-year bug
function daysInMonth(y, m) { /* ...fixed... */ }

// service-b: a copy-paste from a year ago -- never got the fix
function daysInMonth(y, m) { /* ...buggy in February... */ }

// The 'same' function now disagrees across services.