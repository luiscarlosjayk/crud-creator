package auth

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"strings"
)

// CognitoSettings holds Cognito configuration
type CognitoSettings struct {
	Region       string
	UserPoolID   string
	Domain       string // Full URL: https://auth.example.com
	ClientID     string
	ClientSecret string
	RedirectURI  string
	LogoutURI    string
	JwksCache    *JwksCache
}

// NewCognitoSettings creates new Cognito settings
func NewCognitoSettings(region, userPoolID, domain, clientID, clientSecret, redirectURI, logoutURI string) (*CognitoSettings, error) {
	authDisabled := os.Getenv("AUTH_DISABLED") == "true" || os.Getenv("AUTH_DISABLED") == "1"
	if !authDisabled && (clientID == "" || clientSecret == "" || domain == "") {
		return nil, fmt.Errorf("missing required Cognito configuration")
	}

	if region == "" {
		region = "us-east-1"
	}

	// Build JWKS URI from user pool ID
	jwksURI := fmt.Sprintf("https://cognito-idp.%s.amazonaws.com/%s/.well-known/jwks.json", region, userPoolID)

	return &CognitoSettings{
		Region:       region,
		UserPoolID:   userPoolID,
		Domain:       domain, // Full URL including https://
		ClientID:     clientID,
		ClientSecret: clientSecret,
		RedirectURI:  redirectURI,
		LogoutURI:    logoutURI,
		JwksCache:    NewJwksCache(jwksURI),
	}, nil
}

// WarmJwksCache pre-fetches the JWKS to warm the cache
func (c *CognitoSettings) WarmJwksCache(ctx context.Context) error {
	_, err := c.JwksCache.Get()
	return err
}

// GetAuthorizationURL returns the Cognito authorization URL
func (c *CognitoSettings) GetAuthorizationURL(state string) string {
	// COGNITO_DOMAIN already includes https:// (e.g., https://auth.crud-creator.luisk.dev)
	authURL := fmt.Sprintf(
		"%s/oauth2/authorize?client_id=%s&response_type=code&scope=openid%%20email%%20profile&redirect_uri=%s&state=%s",
		c.Domain, c.ClientID,
		url.QueryEscape(c.RedirectURI), url.QueryEscape(state),
	)
	return authURL
}

// GetLogoutURL returns the Cognito logout URL
func (c *CognitoSettings) GetLogoutURL() string {
	return fmt.Sprintf(
		"%s/logout?client_id=%s&logout_uri=%s",
		c.Domain, c.ClientID,
		url.QueryEscape(c.LogoutURI),
	)
}

// TokenResponse represents the token response from Cognito
type TokenResponse struct {
	AccessToken  string `json:"access_token"`
	IDToken      string `json:"id_token"`
	TokenType    string `json:"token_type"`
	ExpiresIn    int    `json:"expires_in"`
	RefreshToken string `json:"refresh_token,omitempty"`
}

// ExchangeCodeForToken exchanges an authorization code for tokens
func (c *CognitoSettings) ExchangeCodeForToken(ctx context.Context, code string) (*TokenResponse, error) {
	// COGNITO_DOMAIN already includes https://
	tokenURL := fmt.Sprintf("%s/oauth2/token", c.Domain)

	data := url.Values{
		"grant_type":    {"authorization_code"},
		"client_id":     {c.ClientID},
		"client_secret": {c.ClientSecret},
		"code":          {code},
		"redirect_uri":  {c.RedirectURI},
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodPost, tokenURL, strings.NewReader(data.Encode()))
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}

	req.Header.Set("Content-Type", "application/x-www-form-urlencoded")

	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to exchange code: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		body, _ := io.ReadAll(resp.Body)
		return nil, fmt.Errorf("token exchange failed: status %d: %s", resp.StatusCode, body)
	}

	var tokenResp TokenResponse
	if err := json.NewDecoder(resp.Body).Decode(&tokenResp); err != nil {
		return nil, fmt.Errorf("failed to decode token response: %w", err)
	}

	return &tokenResp, nil
}

// ValidateAccessToken validates an access token and returns claims
func (c *CognitoSettings) ValidateAccessToken(token string) (*UserClaims, error) {
	return c.JwksCache.ValidateToken(token)
}
