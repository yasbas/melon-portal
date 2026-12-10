use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct LicenseApi {
    /// Requests per minute each IP address may send to /api/v1.
    #[env("LICENSE_API_RATE_LIMIT", default = 60)]
    pub rate_limit: u32,
}
