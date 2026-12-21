mod infer;
mod multipart;
mod request;

pub use multipart::MultipartForm;
pub use request::Request;

pub(crate) use infer::infer_route;
