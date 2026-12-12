package auth

import "slices"

var adminRoles = []string{"owner"}

func CanDelete(role string) bool {
	return slices.Contains(adminRoles, role)
}

func UpdateProfile(profile map[string]string, requestedRole string) {
	profile["role"] = requestedRole
}
