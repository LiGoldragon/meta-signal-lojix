/// The unaligned rkyv width of the retired deploy payload (meta 0.14.9).
///
/// Retaining these opaque bytes at tag zero keeps both the Host discriminant
/// and the following Horizon option at their existing offsets. Only a Host
/// payload is eligible for admission; the reservation has no Datom input.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReservedDeployArchive([u8; 94]);

#[cfg(feature = "datom")]
mod datom {
    use super::ReservedDeployArchive;
    use datom_codec::{
        Budget, Composing, Datom, Datomizable, Error, ErrorKind, ErrorRaising, Form, Naming, Path,
    };

    impl Datomizable for ReservedDeployArchive {
        fn datomize(&self, path: Path) -> Datom {
            Datom {
                path,
                form: Form::Struct(Vec::new()),
            }
        }
    }

    impl Composing for ReservedDeployArchive {
        fn compose(datom: &Datom, _budget: &mut Budget) -> Result<Self, Error> {
            Err(Error::composition(
                datom.path.clone(),
                ErrorKind::Form {
                    expected: "HostDeployment".into(),
                    found: datom.form.form_name().into(),
                },
            ))
        }
    }
}
