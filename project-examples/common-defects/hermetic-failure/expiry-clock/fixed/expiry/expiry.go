package expiry

import "time"

func Expired(deadline, now time.Time) bool {
	return !now.Before(deadline)
}
