use ohkami::{Response, Status};

pub async fn get_recipe() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("got recipe");
    return response;
}

pub async fn add_recipe() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("added recipe");
    return response;
}

pub async fn remove_recipe() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("removed recipe");
    return response;
}

pub async fn update_recipe() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("updated recipe");
    return response;
}