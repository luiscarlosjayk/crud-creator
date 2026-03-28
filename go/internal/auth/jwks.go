package auth

import (
	"crypto/rsa"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"math/big"
	"net/http"
	"sync"
	"time"

	"github.com/golang-jwt/jwt/v5"
)

// JWKS represents a JSON Web Key Set
type JWKS struct {
	Keys []JWK `json:"keys"`
}

// JWK represents a JSON Web Key
type JWK struct {
	Kty string `json:"kty"`
	Kid string `json:"kid"`
	Use string `json:"use"`
	N   string `json:"n"`
	E   string `json:"e"`
}

// JwksCache manages JWKS caching with automatic refresh
type JwksCache struct {
	mu        sync.RWMutex
	jwks      *JWKS
	issuer    string
	lastFetch time.Time
	ttl       time.Duration
}

// NewJwksCache creates a new JWKS cache
func NewJwksCache(issuer string) *JwksCache {
	return &JwksCache{
		issuer: issuer,
		ttl:    time.Hour, // Cache for 1 hour
	}
}

// Get returns the cached JWKS or fetches a new one if expired
func (c *JwksCache) Get() (*JWKS, error) {
	c.mu.RLock()
	if c.jwks != nil && time.Since(c.lastFetch) < c.ttl {
		defer c.mu.RUnlock()
		return c.jwks, nil
	}
	c.mu.RUnlock()

	// Fetch new JWKS
	return c.Refresh()
}

// Refresh forces a refresh of the JWKS
func (c *JwksCache) Refresh() (*JWKS, error) {
	c.mu.Lock()
	defer c.mu.Unlock()

	jwksURL := c.issuer + "/.well-known/jwks.json"
	resp, err := http.Get(jwksURL)
	if err != nil {
		return nil, fmt.Errorf("failed to fetch JWKS: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		body, _ := io.ReadAll(resp.Body)
		return nil, fmt.Errorf("failed to fetch JWKS: status %d: %s", resp.StatusCode, body)
	}

	var jwks JWKS
	if err := json.NewDecoder(resp.Body).Decode(&jwks); err != nil {
		return nil, fmt.Errorf("failed to decode JWKS: %w", err)
	}

	c.jwks = &jwks
	c.lastFetch = time.Now()
	return &jwks, nil
}

// GetKey retrieves a public key by kid
func (c *JwksCache) GetKey(kid string) (*rsa.PublicKey, error) {
	jwks, err := c.Get()
	if err != nil {
		return nil, err
	}

	for _, key := range jwks.Keys {
		if key.Kid == kid {
			return c.jwkToRSAPublicKey(&key)
		}
	}

	// Try refreshing if key not found
	jwks, err = c.Refresh()
	if err != nil {
		return nil, err
	}

	for _, key := range jwks.Keys {
		if key.Kid == kid {
			return c.jwkToRSAPublicKey(&key)
		}
	}

	return nil, fmt.Errorf("key not found: %s", kid)
}

// jwkToRSAPublicKey converts a JWK to an RSA public key
func (c *JwksCache) jwkToRSAPublicKey(jwk *JWK) (*rsa.PublicKey, error) {
	// Decode N and E from base64url
	nBytes, err := base64.RawURLEncoding.DecodeString(jwk.N)
	if err != nil {
		return nil, fmt.Errorf("failed to decode N: %w", err)
	}

	eBytes, err := base64.RawURLEncoding.DecodeString(jwk.E)
	if err != nil {
		return nil, fmt.Errorf("failed to decode E: %w", err)
	}

	// Convert to big.Int
	n := new(big.Int).SetBytes(nBytes)

	// E is typically 65537 (AQAB in base64url)
	var e int
	for _, b := range eBytes {
		e = e*256 + int(b)
	}

	return &rsa.PublicKey{
		N: n,
		E: e,
	}, nil
}

// ValidateToken validates a JWT token using cached JWKS
func (c *JwksCache) ValidateToken(tokenString string) (*UserClaims, error) {
	// Parse token without verification to get kid
	token, _, err := new(jwt.Parser).ParseUnverified(tokenString, &UserClaims{})
	if err != nil {
		return nil, fmt.Errorf("failed to parse token: %w", err)
	}

	claims, ok := token.Claims.(*UserClaims)
	if !ok {
		return nil, fmt.Errorf("invalid claims type")
	}

	kid, ok := token.Header["kid"].(string)
	if !ok {
		return nil, fmt.Errorf("missing kid in token header")
	}

	// Get public key
	pubKey, err := c.GetKey(kid)
	if err != nil {
		return nil, fmt.Errorf("failed to get public key: %w", err)
	}

	// Verify and parse token with key
	token, err = jwt.ParseWithClaims(tokenString, &UserClaims{}, func(token *jwt.Token) (interface{}, error) {
		if _, ok := token.Method.(*jwt.SigningMethodRSA); !ok {
			return nil, fmt.Errorf("unexpected signing method: %v", token.Header["alg"])
		}
		return pubKey, nil
	})
	if err != nil {
		return nil, fmt.Errorf("failed to verify token: %w", err)
	}

	claims, ok = token.Claims.(*UserClaims)
	if !ok || !token.Valid {
		return nil, fmt.Errorf("invalid token")
	}

	return claims, nil
}
