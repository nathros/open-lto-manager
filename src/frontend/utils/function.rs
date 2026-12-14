use dioxus::prelude::*;

pub fn fn_link(link: String) -> impl Fn(Event<MouseData>) {
    move |evt: MouseEvent| {
        evt.stop_propagation();
        use_navigator().push(link.to_owned());
    }
}

pub fn fn_link_follow(link: String) {
    use_navigator().push(link);
}

pub fn fn_is_enter(event: &Event<KeyboardData>) -> bool {
    event.code() == Code::Enter || event.code() == Code::NumpadEnter
}

pub fn fn_is_escape(event: &Event<KeyboardData>) -> bool {
    event.code() == Code::Escape
}

pub async fn fn_api_bool_response<F>(
    prefix: &'static str,
    mut error: Signal<String>,
    mut work: impl FnMut() -> F + 'static,
    mut success: impl FnMut(),
) where
    F: Future<Output = Result<bool>> + 'static,
{
    // https://github.com/rust-lang/rust/issues/62290
    // TODO Use pub async fn fn_api_bool_response(..., f:n impl async Fn()) when stable
    match work().await {
        Ok(added) => {
            if added {
                success();
            } else {
                error.set(format!("{} returned false", prefix))
            }
        }
        Err(e) => error.set(format!("{} failure {}", prefix, e)),
    }
}
