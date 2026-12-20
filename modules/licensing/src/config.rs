use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct LicenseApi {
    /// Requests per minute each IP address may send to /api/v1.
    #[env("LICENSE_API_RATE_LIMIT", default = 60)]
    pub rate_limit: u32,
}

#[derive(Debug, Clone, Section)]
pub struct PluginUpdates {
    /// Hours a download URL from an update check stays valid.
    #[env("UPDATE_DOWNLOAD_URL_TTL_HOURS", default = 48)]
    pub url_ttl_hours: i64,
    /// Downloads each site may make of each plugin per day.
    #[env("UPDATE_DOWNLOADS_DAILY_LIMIT", default = 5)]
    pub downloads_daily_limit: i64,
    /// Requests per minute each IP address may send to /downloadupdate.
    #[env("UPDATE_DOWNLOADS_RATE_LIMIT", default = 10)]
    pub downloads_rate_limit: u32,
}
