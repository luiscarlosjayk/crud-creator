use aws_sdk_s3::Client as S3Client;
use db::repository::Repository;

use crate::cognito::{CognitoSettings, JwksCache};

#[derive(Debug, Clone)]
pub struct AppState {
    pub repository: Repository,
    pub cognito_settings: CognitoSettings,
    pub jwks_cache: JwksCache,
    pub s3_client: S3Client,
    pub media_bucket_name: String,
}
