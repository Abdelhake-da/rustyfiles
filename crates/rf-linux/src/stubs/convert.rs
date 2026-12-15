    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use rf_convert::{PictureFormat, PictureOptions};

    pub struct Outcome {
        pub source: PathBuf,
        pub result: anyhow::Result<PathBuf>,
    }

    pub fn picture(_source: &Path, _format: PictureFormat, _options: &PictureOptions) -> anyhow::Result<PathBuf> {
        anyhow::bail!("picture conversion is not implemented on Linux yet")
    }
    pub fn pictures(
        sources: &[PathBuf],
        _format: PictureFormat,
        _options: &PictureOptions,
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(u32, u32, &str) + Sync),
    ) -> Vec<Outcome> {
        sources.iter().map(|s| Outcome {
            source: s.clone(),
            result: Err(anyhow::anyhow!("picture conversion is not implemented on Linux yet")),
        }).collect()
    }

    pub fn pictures_with(
        sources: &[PathBuf],
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(u32, u32, &str) + Sync),
        _convert: &(dyn Fn(&Path) -> anyhow::Result<PathBuf> + Sync + std::panic::RefUnwindSafe),
    ) -> Vec<Outcome> {
        sources.iter().map(|s| Outcome {
            source: s.clone(),
            result: Err(anyhow::anyhow!("picture conversion is not implemented on Linux yet")),
        }).collect()
    }
