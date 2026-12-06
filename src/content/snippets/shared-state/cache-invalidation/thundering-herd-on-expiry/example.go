// SMELL: TTL with no jitter -> thundering herd on expiry
cache.Set(key, val, 60*time.Second)   // 10k keys expire at once

// RIGHT: add jitter so expirations spread out
ttl := 60*time.Second + time.Duration(rand.Intn(15))*time.Second
cache.Set(key, val, ttl)