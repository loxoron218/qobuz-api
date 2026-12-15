//! Service delegates for user library (favorites) operations.

use tokio::runtime::Runtime;

use crate::api::{
    content::records::UserFavorites,
    favorites::{
        add_user_favorites, delete_user_favorites, get_user_favorite_ids, get_user_favorites,
    },
    service_state::QobuzApiService,
};

impl QobuzApiService {
    delegate!(
        /// Adds items to the user's favorites.
        ///
        /// # Arguments
        ///
        /// * `item_ids` - IDs of items to favorite
        /// * `item_type` - Type of items (`"album"`, `"artist"`, or `"track"`)
        ///
        /// # Returns
        ///
        /// `Ok(())` on success.
        pub fn add_user_favorites(item_ids: &[i32], item_type: &str) -> () = add_user_favorites
    );

    delegate!(
        /// Removes items from the user's favorites.
        ///
        /// # Arguments
        ///
        /// * `item_ids` - IDs of items to remove
        /// * `item_type` - Type of items (`"album"`, `"artist"`, or `"track"`)
        ///
        /// # Returns
        ///
        /// `Ok(())` on success.
        pub fn delete_user_favorites(item_ids: &[i32], item_type: &str) -> () = delete_user_favorites
    );

    delegate!(
        /// Retrieves the user's favorites list.
        ///
        /// # Arguments
        ///
        /// * `item_type` - Type of items to retrieve
        /// * `limit` - Maximum number of results
        /// * `offset` - Pagination offset
        ///
        /// # Returns
        ///
        /// The user's favorited items grouped by type.
        pub fn get_user_favorites(item_type: &str, limit: Option<i32>, offset: Option<i32>) -> UserFavorites = get_user_favorites
    );

    delegate!(
        /// Retrieves only the favorite IDs grouped by type.
        ///
        /// # Returns
        ///
        /// The user's favorite IDs grouped by type.
        pub fn get_user_favorite_ids() -> UserFavorites = get_user_favorite_ids
    );
}

#[cfg(test)]
mod tests {
    use crate::api::dev_server::setup_mock_service;

    fn exercise_add_user_favorites_succeeds() -> Option<()> {
        let (_, service) = setup_mock_service(200, "{}", true)?;
        let res_3 = service.add_user_favorites(&[1, 2], "track");
        assert!(res_3.is_ok(), "add_user_favorites must succeed: {res_3:?}");
        Some(())
    }

    fn exercise_delete_user_favorites_succeeds() -> Option<()> {
        let (_, service) = setup_mock_service(200, "{}", true)?;
        let res_3 = service.delete_user_favorites(&[1, 2], "track");
        assert!(
            res_3.is_ok(),
            "delete_user_favorites must succeed: {res_3:?}"
        );
        Some(())
    }

    fn exercise_get_user_favorites_returns_ids() -> Option<()> {
        let (_, service) = setup_mock_service(200, r#"{"track_ids":[1,2]}"#, true)?;
        let res_3 = service.get_user_favorites("track", Some(50), None);
        assert!(res_3.is_ok(), "get_user_favorites must succeed: {res_3:?}");
        let Ok(favorites) = res_3 else {
            return None;
        };
        assert!(
            favorites.track_ids == Some(vec![1, 2]),
            "{}",
            format!("unexpected track ids: {:?}", favorites.track_ids)
        );
        Some(())
    }

    fn exercise_get_user_favorite_ids_returns_ids() -> Option<()> {
        let (_, service) = setup_mock_service(200, r#"{"track_ids":[7]}"#, true)?;
        let res_3 = service.get_user_favorite_ids();
        assert!(
            res_3.is_ok(),
            "get_user_favorite_ids must succeed: {res_3:?}"
        );
        let Ok(favorites) = res_3 else {
            return None;
        };
        assert!(
            favorites.track_ids == Some(vec![7]),
            "{}",
            format!("unexpected track ids: {:?}", favorites.track_ids)
        );
        Some(())
    }

    #[test]
    fn add_user_favorites_succeeds() {
        assert!(
            exercise_add_user_favorites_succeeds().is_some(),
            "add_user_favorites_succeeds must verify"
        );
    }

    #[test]
    fn delete_user_favorites_succeeds() {
        assert!(
            exercise_delete_user_favorites_succeeds().is_some(),
            "delete_user_favorites_succeeds must verify"
        );
    }

    #[test]
    fn get_user_favorites_returns_ids() {
        assert!(
            exercise_get_user_favorites_returns_ids().is_some(),
            "get_user_favorites_returns_ids must verify"
        );
    }

    #[test]
    fn get_user_favorite_ids_returns_ids() {
        assert!(
            exercise_get_user_favorite_ids_returns_ids().is_some(),
            "get_user_favorite_ids_returns_ids must verify"
        );
    }
}
