package auth

import "github.com/golang-jwt/jwt/v5"

// UserClaims represents JWT claims from Cognito access token
type UserClaims struct {
	Sub             string   `json:"sub"`
	Email           string   `json:"email"`
	EmailVerified   bool     `json:"email_verified"`
	Name            string   `json:"name"`
	PreferredName   string   `json:"preferred_username"`
	GivenName       string   `json:"given_name"`
	FamilyName      string   `json:"family_name"`
	CognitoGroups   []string `json:"cognito:groups"`
	TokenUse        string   `json:"token_use"`
	Scope           string   `json:"scope"`
	AuthTime        int64    `json:"auth_time"`
	Iss             string   `json:"iss"`
	Aud             string   `json:"aud"`
	Exp             int64    `json:"exp"`
	Iat             int64    `json:"iat"`
	jwt.RegisteredClaims
}

// PrimaryGroup returns the first group if available
func (c *UserClaims) PrimaryGroup() string {
	if len(c.CognitoGroups) > 0 {
		return c.CognitoGroups[0]
	}
	return ""
}

// HasGroup checks if user belongs to a group
func (c *UserClaims) HasGroup(group string) bool {
	for _, g := range c.CognitoGroups {
		if g == group {
			return true
		}
	}
	return false
}

// DisplayName returns the best display name: email > preferred_username > name > sub
func (c *UserClaims) DisplayName() string {
	if c.Email != "" {
		return c.Email
	}
	if c.PreferredName != "" {
		return c.PreferredName
	}
	if c.Name != "" {
		return c.Name
	}
	return c.Sub
}
