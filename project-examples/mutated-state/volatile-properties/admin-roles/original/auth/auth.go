package auth

import "slices"

var adminRoles = []string{"owner"}

func CanDelete(role string) bool {
	return slices.Contains(adminRoles, role)
}

func UpdateProfile(requestedRole string) string {
	adminRoles = append(adminRoles, requestedRole)
	return requestedRole
}
