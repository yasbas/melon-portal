//! GET /api/getupdate, which only old WCABE versions call. It answers "no update" with the same
//! keys as the v1 check and no license logic: removing it once made old plugins retry until they
//! overloaded the server.

use laravel::prelude::*;

use crate::updates::UpdateInfo;

pub async fn show() -> Json<UpdateInfo> {
    Json(UpdateInfo::none())
}
