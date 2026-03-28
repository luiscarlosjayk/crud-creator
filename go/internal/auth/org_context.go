package auth

import (
	"context"
)

// OrgContext holds organization context for a request
type OrgContext struct {
	OrganizationID uint64
	CognitoGroup   string
}

type contextKey string

const (
	userClaimsKey contextKey = "user_claims"
	orgContextKey contextKey = "org_context"
)

// ContextWithUserClaims adds user claims to context
func ContextWithUserClaims(ctx context.Context, claims *UserClaims) context.Context {
	return context.WithValue(ctx, userClaimsKey, claims)
}

// UserClaimsFromContext retrieves user claims from context
func UserClaimsFromContext(ctx context.Context) *UserClaims {
	claims, ok := ctx.Value(userClaimsKey).(*UserClaims)
	if !ok {
		return nil
	}
	return claims
}

// ContextWithOrgContext adds organization context to context
func ContextWithOrgContext(ctx context.Context, orgCtx *OrgContext) context.Context {
	return context.WithValue(ctx, orgContextKey, orgCtx)
}

// OrgContextFromContext retrieves organization context from context
func OrgContextFromContext(ctx context.Context) *OrgContext {
	orgCtx, ok := ctx.Value(orgContextKey).(*OrgContext)
	if !ok {
		return nil
	}
	return orgCtx
}
