// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.272012
//+ Revised: 	2026/11/29 22:38:41.272012
// -----------------------------------------------------------------------------

//! What an account shows of itself: a display name and one picture. The app crops, resizes and
//! re-encodes the picture (so the server stays light and a photo's location data never leaves the
//! computer); the server only checks that it is a 256 x 256 PNG.

mod display_name;
mod picture;

use orin_backend_accounts::{Account, AccountId, StoreFuture};

pub use display_name::{BadDisplayName, DisplayName};
pub use picture::{PICTURE_LIMIT, Picture, PictureError, SIDE};

/// A picture as stored, with the revision its `ETag` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredPicture {
    pub png: Vec<u8>,
    pub revision: i64,
}

pub trait ProfileStore: Send + Sync {
    /// Sets the display name; `None` puts the username back.
    fn set_display_name(
        &self,
        account: AccountId,
        name: Option<DisplayName>,
    ) -> StoreFuture<'_, Account>;
    /// Replaces the picture under a revision never used before.
    fn put_picture(&self, account: AccountId, picture: Picture) -> StoreFuture<'_, Account>;
    fn picture(&self, account: AccountId) -> StoreFuture<'_, Option<StoredPicture>>;
    fn delete_picture(&self, account: AccountId) -> StoreFuture<'_, ()>;
}
