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
	Domain       string
	ClientID     string
	ClientSecret string
	RedirectURI  string
	JwksCache    *JwksCache
}

// NewCognitoSettings creates new Cognito settings
func NewCognitoSettings(region, domain, clientID, clientSecret, redirectURI string) (*CognitoSettings, error) {
	authDisabled := os.Getenv("AUTH_DISABLED") == "true" || os.Getenv("AUTH_DISABLED") == "1"
	if !authDisabled && (clientID == "" || clientSecret == "" || domain == "") {
		return nil, fmt.Errorf("missing required Cognito configuration")
	}

	if region == "" {
		region = "us-east-1"
	}

	issuer := fmt.Sprintf("https://%s.auth.%s.amazoncognito.com", domain, region)

	return &CognitoSettings{
		Region:       region,
		Domain:       domain,
		ClientID:     clientID,
		ClientSecret: clientSecret,
		RedirectURI:  redirectURI,
		JwksCache:    NewJwksCache(issuer),
	}, nil
}

// WarmJwksCache pre-fetches the JWKS to warm the cache
func (c *CognitoSettings) WarmJwksCache(ctx context.Context) error {
	_, err := c.JwksCache.Get()
	return err
}

// GetAuthorizationURL returns the Cognito authorization URL
func (c *CognitoSettings) GetAuthorizationURL(state string) string {
	authURL := fmt.Sprintf(
		"https://%s.auth.%s.amazoncognito.com/oauth2/authorize?"+
			"client_id=%s&response_type=code&scope=openid%%20email%%20profile&"+
			"redirect_uri=%s&state=%s",
		c.Domain, c.Region, c.ClientID,
		url.QueryEscape(c.RedirectURI), url.QueryEscape(state),
	)
	return authURL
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
	tokenURL := fmt.Sprintf(
		"https://%s.auth.%s.amazoncognito.com/oauth2/token",
		c.Domain, c.Region,
	)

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
