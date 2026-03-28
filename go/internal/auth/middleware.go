package auth

import (
	"log/slog"
	"net/http"
	"os"
	"strings"
	"time"

	"github.com/golang-jwt/jwt/v5"
)

// Middleware creates a Chi middleware for JWT authentication
func Middleware(cognitoSettings *CognitoSettings) func(next http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			// Public paths: exact match for specific routes, prefix match for /auth/ and /assets/
			path := r.URL.Path
			isPublic := path == "/" || path == "/health" ||
				strings.HasPrefix(path, "/auth/") ||
				strings.HasPrefix(path, "/assets/")

			if isPublic {
				next.ServeHTTP(w, r)
				return
			}

			// Extract token from cookie
			cookie, err := r.Cookie("access_token")
			if err != nil || cookie.Value == "" {
				// Auth disabled bypass: inject mock claims when no token
				if os.Getenv("AUTH_DISABLED") == "true" || os.Getenv("AUTH_DISABLED") == "1" {
					slog.Debug("auth disabled: injecting mock user claims")
					mockClaims := &UserClaims{
						Sub:           "local-dev-user",
						Email:         "dev@localhost",
						CognitoGroups: []string{"default"},
						RegisteredClaims: jwt.RegisteredClaims{
							ExpiresAt: jwt.NewNumericDate(time.Now().Add(24 * time.Hour)),
						},
					}
					mockOrg := &OrgContext{
						CognitoGroup:   "default",
						OrganizationID: 1,
					}
					ctx := ContextWithUserClaims(r.Context(), mockClaims)
					ctx = ContextWithOrgContext(ctx, mockOrg)
					next.ServeHTTP(w, r.WithContext(ctx))
					return
				}
				http.Redirect(w, r, "/auth/login", http.StatusFound)
				return
			}

			token := cookie.Value

			// Validate token
			claims, err := cognitoSettings.ValidateAccessToken(token)
			if err != nil {
				slog.Debug("invalid token", "error", err)
				http.Redirect(w, r, "/auth/login", http.StatusFound)
				return
			}

			// Check token expiration
			if claims.ExpiresAt != nil && claims.ExpiresAt.Time.Before(time.Now()) {
				slog.Debug("token expired")
				http.Redirect(w, r, "/auth/login", http.StatusFound)
				return
			}

			// Get organization from user's primary group
			orgContext := &OrgContext{
				CognitoGroup: claims.PrimaryGroup(),
			}

			// In a production system, you would look up the organization ID from the group
			// For now, we'll use a placeholder that would be set by the application
			if orgContext.CognitoGroup != "" {
				// TODO: Implement group-to-org mapping
				orgContext.OrganizationID = 1 // Default org
			}

			// Add to request context
			ctx := ContextWithUserClaims(r.Context(), claims)
			ctx = ContextWithOrgContext(ctx, orgContext)

			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}
