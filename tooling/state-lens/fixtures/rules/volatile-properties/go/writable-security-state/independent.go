package auth

var recentRoles []string

func UpdateProfile(requestedRole string) {
	recentRoles = append(recentRoles, requestedRole)
}
