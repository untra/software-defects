// SMELL: write the DB, forget the cache -> stale forever
func Update(id string, v Value) {
    db.Write(id, v)               // cache still holds the old value
}

// RIGHT: invalidate (or update) the cache as part of the write
func Update(id string, v Value) {
    db.Write(id, v)
    cache.Delete(id)              // next read repopulates from db
}