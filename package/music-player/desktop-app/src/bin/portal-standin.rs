// Temporary stand-in settings portal for the before/after screenshots; removed before the branch lands.
use zbus::{
    OwnedVariant,
    Variant,
};

struct Portal {
    scale: f64,
}

#[zbus::interface(name = "org.freedesktop.portal.Settings")]
impl Portal {
    fn read_one(
        &self,
        namespace: &str,
        key: &str,
    ) -> zbus::fdo::Result<OwnedVariant> {
        if namespace == "org.gnome.desktop.interface" && key == "text-scaling-factor" {
            let value: Variant<'static> = Variant::from(self.scale);
            return OwnedVariant::try_from(value)
                .map_err(|error| zbus::fdo::Error::Failed(error.to_string()));
        }
        return Err(zbus::fdo::Error::UnknownProperty(format!(
            "Unknown property '{namespace} {key}'"
        )));
    }
}

fn main() {
    let scale: f64 = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(1.0);
    let _connection = zbus::block_on(async move {
        zbus::connection::Builder::session()
            .serve_at("/org/freedesktop/portal/desktop", Portal { scale })
            .expect("serve portal")
            .name("org.freedesktop.portal.Desktop")
            .expect("own portal name")
            .build()
            .await
            .expect("portal built")
    });
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
