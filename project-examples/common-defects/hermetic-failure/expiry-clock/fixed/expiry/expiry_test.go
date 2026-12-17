package expiry_test

import (
	"example/expiry"
	"fmt"
	"testing"
	"time"
)

func TestExpiresAtDeadline(t *testing.T) {
	deadline := time.Unix(0, 0)
	fmt.Println(expiry.Expired(deadline, deadline.Add(-time.Nanosecond)), expiry.Expired(deadline, deadline))
}
