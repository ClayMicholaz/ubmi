use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_home_with_a_login_prompt(app: Application) {
    app.get("/home")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("username", None::<String>);
}

#[laravel::test]
async fn signed_in_users_see_their_name_on_home(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/home")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("username", user.name);

    Ok(())
}
