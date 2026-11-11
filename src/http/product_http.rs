use ohkami::{Response, Status};

pub async fn get_product() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("got product");
    return response;
}

pub async fn add_product() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("added product");
    return response;
}

pub async fn remove_product() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("removed product");
    return response;
}

pub async fn update_product() -> Response {
    let mut response = Response::new(Status::OK);
    response.set_text("updated product");
    return response;
}