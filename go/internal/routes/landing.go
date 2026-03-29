package routes

import (
	"encoding/base64"
	"encoding/json"
	"log/slog"
	"net/http"
	"strings"

	"github.com/crud-creator/go/templates/pages"
)

// LandingHandler serves the landing page
func LandingHandler(w http.ResponseWriter, r *http.Request) {
	// Try to extract display name from id_token cookie (without full validation)
	var userEmail string
	if cookie, err := r.Cookie("id_token"); err == nil && cookie.Value != "" {
		userEmail = extractEmailFromIDToken(cookie.Value)
	}

	// Render landing page with optional user email
	w.Header().Set("Content-Type", "text/html")
	pages.Landing(userEmail).Render(r.Context(), w)
}

// extractEmailFromIDToken decodes the JWT payload to get the email
// This is for display only — no cryptographic validation needed here
func extractEmailFromIDToken(token string) string {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return ""
	}

	// Decode the payload (second part)
	payload, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		slog.Debug("failed to decode id_token payload", "error", err)
		return ""
	}

	var claims struct {
		Email            string `json:"email"`
		PreferredName    string `json:"preferred_username"`
		CognitoUsername  string `json:"cognito:username"`
		Sub              string `json:"sub"`
	}

	if err := json.Unmarshal(payload, &claims); err != nil {
		slog.Debug("failed to parse id_token claims", "error", err)
		return ""
	}

	// Fallback chain: email > preferred_username > cognito:username > sub
	if claims.Email != "" {
		return claims.Email
	}
	if claims.PreferredName != "" {
		return claims.PreferredName
	}
	if claims.CognitoUsername != "" {
		return claims.CognitoUsername
	}
	return claims.Sub
}
