use ohkami::{Response, Status};

pub async fn get_dish() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("got dish");
    return response;
}

pub async fn add_dish() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("added dish");
    return response;
}

pub async fn remove_dish() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("removed dish");
    return response;
}
pub async fn update_dish() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("updated dish");
    return response;
}