package auth

import (
	"log/slog"
	"net/http"
	"os"
	"strings"
	"time"
	"unicode"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/services"
	"github.com/golang-jwt/jwt/v5"
)

// Middleware creates a Chi middleware for JWT authentication
func Middleware(cognitoSettings *CognitoSettings, repo db.SimpleGraph) func(next http.Handler) http.Handler {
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

					// Resolve or auto-create default organization
					orgService := services.NewOrganizationService(repo)
					org, err := orgService.GetByCognitoGroup(r.Context(), "default")
					if err != nil {
						slog.Info("Default organization not found, auto-creating")
						org, err = orgService.CreateAndReturn(r.Context(), "Default Organization")
						if err != nil {
							slog.Error("failed to auto-create default organization", "error", err)
							http.Error(w, "Internal server error", http.StatusInternalServerError)
							return
						}
					}

					mockOrg := &OrgContext{
						CognitoGroup:   "default",
						OrganizationID: org.ID,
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

			// Resolve organization from user's primary Cognito group
			cognitoGroup := claims.PrimaryGroup()
			if cognitoGroup == "" {
				cognitoGroup = "default"
			}

			orgService := services.NewOrganizationService(repo)
			org, err := orgService.GetByCognitoGroup(r.Context(), cognitoGroup)
			if err != nil {
				// Auto-create organization for this Cognito group
				slog.Info("Organization for group not found, auto-creating", "group", cognitoGroup)
				orgName := capitalize(cognitoGroup) + " Organization"
				org, err = orgService.CreateAndReturn(r.Context(), orgName)
				if err != nil {
					slog.Error("failed to auto-create organization", "error", err, "group", cognitoGroup)
					http.Error(w, "Organization not found", http.StatusInternalServerError)
					return
				}
			}

			orgContext := &OrgContext{
				CognitoGroup:   cognitoGroup,
				OrganizationID: org.ID,
			}

			// Add to request context
			ctx := ContextWithUserClaims(r.Context(), claims)
			ctx = ContextWithOrgContext(ctx, orgContext)

			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}

func capitalize(s string) string {
	if s == "" {
		return s
	}
	runes := []rune(s)
	runes[0] = unicode.ToUpper(runes[0])
	return string(runes)
}
