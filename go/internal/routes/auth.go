package routes

import (
	"log/slog"
	"net/http"
	"time"

	"github.com/crud-creator/go/internal/appctx"
)

// LoginHandler initiates OAuth flow
func LoginHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	if appState == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	state := "state-" + time.Now().Format("20060102150405")
	authURL := appState.CognitoSettings.GetAuthorizationURL(state)

	// Store state in secure cookie
	http.SetCookie(w, &http.Cookie{
		Name:     "oauth_state",
		Value:    state,
		Path:     "/",
		MaxAge:   300, // 5 minutes
		HttpOnly: true,
		Secure:   !appState.Environment.IsLocal(),
		SameSite: http.SameSiteLaxMode,
	})

	http.Redirect(w, r, authURL, http.StatusFound)
}

// CallbackHandler handles OAuth callback
func CallbackHandler(w http.ResponseWriter, r *http.Request) {
	appState := appctx.AppStateFromContext(r.Context())
	if appState == nil {
		http.Error(w, "Internal error", http.StatusInternalServerError)
		return
	}

	code := r.URL.Query().Get("code")
	state := r.URL.Query().Get("state")

	if code == "" {
		slog.Error("missing code in callback")
		http.Error(w, "Missing code", http.StatusBadRequest)
		return
	}

	// Verify state
	stateCookie, err := r.Cookie("oauth_state")
	if err != nil || stateCookie.Value != state {
		slog.Error("invalid state", "error", err)
		http.Error(w, "Invalid state", http.StatusBadRequest)
		return
	}

	// Exchange code for token
	tokenResp, err := appState.CognitoSettings.ExchangeCodeForToken(r.Context(), code)
	if err != nil {
		slog.Error("failed to exchange code", "error", err)
		http.Error(w, "Failed to exchange code", http.StatusInternalServerError)
		return
	}

	isSecure := !appState.Environment.IsLocal()

	// Set access token cookie
	http.SetCookie(w, &http.Cookie{
		Name:     "access_token",
		Value:    tokenResp.AccessToken,
		Path:     "/",
		MaxAge:   tokenResp.ExpiresIn,
		HttpOnly: true,
		Secure:   isSecure,
		SameSite: http.SameSiteLaxMode,
	})

	// Set ID token cookie
	if tokenResp.IDToken != "" {
		http.SetCookie(w, &http.Cookie{
			Name:     "id_token",
			Value:    tokenResp.IDToken,
			Path:     "/",
			MaxAge:   tokenResp.ExpiresIn,
			HttpOnly: true,
			Secure:   isSecure,
			SameSite: http.SameSiteLaxMode,
		})
	}

	// Set refresh token cookie (30 days)
	if tokenResp.RefreshToken != "" {
		http.SetCookie(w, &http.Cookie{
			Name:     "refresh_token",
			Value:    tokenResp.RefreshToken,
			Path:     "/",
			MaxAge:   30 * 24 * 3600, // 30 days
			HttpOnly: true,
			Secure:   isSecure,
			SameSite: http.SameSiteLaxMode,
		})
	}

	// Clear state cookie
	http.SetCookie(w, &http.Cookie{
		Name:     "oauth_state",
		Value:    "",
		Path:     "/",
		MaxAge:   -1,
		HttpOnly: true,
	})

	http.Redirect(w, r, "/", http.StatusFound)
}

// LogoutHandler clears session and redirects to Cognito logout
func LogoutHandler(w http.ResponseWriter, r *http.Request) {
	// Clear all auth cookies
	for _, name := range []string{"access_token", "id_token", "refresh_token"} {
		http.SetCookie(w, &http.Cookie{
			Name:     name,
			Value:    "",
			Path:     "/",
			MaxAge:   -1,
			HttpOnly: true,
		})
	}

	// Redirect to Cognito logout if configured
	appState := appctx.AppStateFromContext(r.Context())
	if appState != nil && appState.CognitoSettings.LogoutURI != "" {
		logoutURL := appState.CognitoSettings.GetLogoutURL()
		http.Redirect(w, r, logoutURL, http.StatusFound)
		return
	}

	http.Redirect(w, r, "/", http.StatusFound)
}
