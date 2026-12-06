package auth

import "slices"

var adminRoles = []string{"owner"}

func CanDelete(role string) bool {
	return slices.Contains(adminRoles, role)
}

func GrantAdmin(actorRole, role string) {
	if slices.Contains(adminRoles, actorRole) {
		adminRoles = append(adminRoles, role)
	}
}
