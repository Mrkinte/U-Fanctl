pub mod control;
pub mod curve;
pub mod device;
pub mod system;
pub mod temperature;

#[cfg(test)]
mod export {
    use std::fs;
    use std::path::Path;

    use ts_rs::TS;

    use super::control::{ControlResponse, ControlUpdateRequest};
    use super::curve::{CurvePointResponse, CurveResponse, CurveUpdateRequest};
    use super::device::DeviceResponse;
    use super::system::SystemInfoResponse;
    use super::temperature::{
        DiskInfoResponse, TemperatureSettingsResponse, TemperatureSettingsUpdateRequest,
    };

    #[test]
    fn export_bindings() {
        let mut output = String::from("// 由 cargo test 从 src/api/dto 导出，不要手改\n\n");

        let declarations = [
            SystemInfoResponse::decl(),
            ControlResponse::decl(),
            ControlUpdateRequest::decl(),
            CurvePointResponse::decl(),
            CurveResponse::decl(),
            CurveUpdateRequest::decl(),
            DeviceResponse::decl(),
            TemperatureSettingsResponse::decl(),
            TemperatureSettingsUpdateRequest::decl(),
            DiskInfoResponse::decl(),
        ];

        for declaration in declarations {
            output.push_str("export ");
            output.push_str(&declaration);
            output.push('\n');
        }

        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("webui/src/api/types.ts");
        fs::write(path, output).unwrap();
    }
}
