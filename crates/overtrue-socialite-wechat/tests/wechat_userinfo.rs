use overtrue_socialite::map_wechat_profile;
use serde_json::json;

#[test]
fn userinfo_mapping_matches_php_socialite_fields() {
    let user = map_wechat_profile(&json!({
        "openid": "o123",
        "nickname": "Chris",
        "headimgurl": "https://wx.qlogo.cn/mmopen/2",
        "sex": 1,
        "province": "Guangdong",
        "city": "Shenzhen",
    }))
    .unwrap();

    assert_eq!(user.id, "o123");
    assert_eq!(user.nickname.as_deref(), Some("Chris"));
    assert_eq!(user.name.as_deref(), Some("Chris"));
    assert_eq!(user.avatar.as_deref(), Some("https://wx.qlogo.cn/mmopen/2"));
}
