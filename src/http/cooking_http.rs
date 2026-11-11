use ohkami::{Response, Status};

pub async fn get_cooking() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("got cooking");
    return response;
}

pub async fn add_cooking() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("added cooking");
    return response;
}

pub async fn remove_cooking() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("removed cooking");
    return response;
}

pub async fn update_cooking() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("updated cooking");
    return response;
}