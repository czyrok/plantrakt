use sycamore_router::Route;

#[derive(Route, Clone)]
pub enum RoutingView {
    #[to("/")]
    Home,
    #[to("/login")]
    Login,
    #[to("/sign-up")]
    SignUp,
    #[to("/my-devices")]
    ShowMyDevices,
    #[to("/my-devices/synchronize")]
    SynchronizeDevice,
    #[to("/my-devices/<device_uuid>/synchronize")] SynchronizeExistingDevice(String),
    #[to("/my-devices/<device_uuid>")] ShowMyDevice(String),
    #[not_found]
    NotFound,
}
