// SMELL: an integer id reinterpreted as a pointer, then written through.
// (type errors x pointer mismanagement)
union { long handle; char *ptr; } u;
u.handle = read_id();              // really an integer id from input
memcpy(u.ptr, payload, len);       // ...used as a pointer -> writes to a wild
                                   // address, corrupting adjacent shared state

// RIGHT: keep the types distinct; resolve the id to a checked object.
long id = read_id();
Object *o = lookup(id);            // id -> a real, bounds-checked object
if (o) memcpy(o->buf, payload, MIN(len, sizeof o->buf));