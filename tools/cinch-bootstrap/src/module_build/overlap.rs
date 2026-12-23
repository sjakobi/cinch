//! A client can check against an exported interface before the producer
//! finishes code generation. Only a completed layer can supply its ABI.
use super::*;

pub(super) const PREVIEW: &str = "preview.cpk";

#[derive(Default)]
pub(super) struct Pipeline {
    pub announce: Option<(String, mpsc::Sender<Event>)>,
    pub pending: Option<PendingLayer>,
}

pub(super) struct PendingLayer {
    pub name: String,
    dir: PathBuf,
    completion: mpsc::Receiver<Arc<Built>>,
    pub accepted: Option<Arc<Built>>,
}

impl PendingLayer {
    pub fn new(config: &Config, name: &str, completion: mpsc::Receiver<Arc<Built>>) -> Self {
        Self {
            name: name.into(),
            dir: config.out.join("modules").join(module_dir_name(name)),
            completion,
            accepted: None,
        }
    }

    pub fn layer(&self) -> Json {
        json::obj([
            ("cpk", s(path_str(&self.dir.join(PREVIEW)))),
            ("delta", s(path_str(&self.dir.join("delta.json")))),
            ("pending", Json::Bool(true)),
            ("key", s("")),
        ])
    }

    pub fn admit(&mut self) -> Result<bool, String> {
        if self.accepted.is_some() {
            return Err("duplicate dependency wait".into());
        }
        let Ok(layer) = self.completion.recv() else {
            return Ok(false);
        };
        let bytes = io(fs::read(self.dir.join(PREVIEW)))?;
        let rows = PackedInterfaces::parse(&bytes)?.documents()?;
        if rows.as_slice() != layer.rows.as_slice() {
            return Err(format!(
                "{}: exported interface changed during emission",
                self.name
            ));
        }
        self.accepted = Some(layer);
        Ok(true)
    }
}

pub(super) type Subscribers = BTreeMap<String, Vec<(usize, mpsc::Sender<Arc<Built>>)>>;

impl ModuleSchedule<'_> {
    pub(super) fn preview_clients(
        &self,
        changed: &str,
        graph: &Graph,
        out: &Path,
        available: &Subscribers,
    ) -> Vec<(usize, String)> {
        self.dependents[self.index[changed]]
            .iter()
            .copied()
            .filter(|&i| self.remaining[i] == 1)
            .filter_map(|i| {
                let name = self.modules[i].0;
                let producer = graph.imports[name]
                    .iter()
                    .find(|p| available.contains_key(*p))?;
                (!out
                    .join("modules")
                    .join(module_dir_name(name))
                    .join("key")
                    .is_file())
                .then(|| (i, producer.clone()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_cold_client_with_one_unfinished_import_can_start() {
        let tmp = sys::TempDir::new("cinch-preview-").unwrap();
        let graph = Graph {
            order: ["a", "b", "small", "large"].map(String::from).into(),
            imports: BTreeMap::from([
                ("a".into(), vec![]),
                ("b".into(), vec![]),
                ("small".into(), vec!["a".into()]),
                ("large".into(), vec!["a".into(), "b".into()]),
            ]),
            sources: BTreeMap::from([("large".into(), vec![0; 100])]),
            closure: BTreeMap::new(),
        };
        let mut schedule = ModuleSchedule::new(&graph);
        let available = Subscribers::from([("a".into(), vec![])]);
        let pick = |s: &ModuleSchedule<'_>, changed| {
            s.preview_clients(changed, &graph, tmp.path(), &available)
        };
        let small = (schedule.index["small"], "a".into());
        let large = (schedule.index["large"], "a".into());
        assert_eq!(pick(&schedule, "a"), vec![small.clone()]);
        schedule.published("b");
        assert_eq!(pick(&schedule, "b"), vec![large.clone()]);
        assert_eq!(pick(&schedule, "a"), vec![large, small]);
        for name in ["large", "small"] {
            let path = tmp.path().join("modules").join(module_dir_name(name));
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("key"), "cached").unwrap();
        }
        assert!(pick(&schedule, "a").is_empty());
    }

    #[test]
    fn producer_failure_cancels_without_reading_a_stale_package() {
        let (tx, rx) = mpsc::channel();
        let mut pending = PendingLayer {
            name: "dependency".into(),
            dir: PathBuf::new(),
            completion: rx,
            accepted: None,
        };
        drop(tx);
        assert!(!pending.admit().unwrap());
        assert!(pending.accepted.is_none());
    }
}
