package auth

import has "slices"

var trusted = []string{"owner", "auditor"}

func Authorize(role string) bool {
	if has.Contains(trusted, role) {
		return true
	}
	return false
}

func Rename(requestedRole string) {
	trusted[len(trusted)-1] = requestedRole
}
