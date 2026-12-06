package expiry

import "time"

func Expired(deadline time.Time) bool {
	return !time.Now().Before(deadline)
}
