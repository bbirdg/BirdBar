//! The graphics card. Load and memory come from the counters Task Manager reads, temperature and fan from the driver.
//! The way to them was found by X1nDi for Smooth (fursonek/smooth#286).
use crate::pdh::{Counter, Query};
use crate::stats::Process;
use std::collections::HashMap;
use std::time::Duration;
use windows::core::w;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gpu {
    pub name: String,
    /// 0–1.
    pub load: f32,
    pub used: u64,
    pub total: u64,
    /// Celsius.
    pub temperature: Option<f32>,
    /// Turns per minute. Many stand still while there is little to do.
    pub fan: Option<u32>,
}

pub struct Meter {
    query: Query,
    engines: Counter,
    memory: Option<Counter>,
    card: Option<Card>,
    /// What the programs did on the engines of the card when last looked.
    work: Vec<Work>,
}

impl Meter {
    /// Takes a moment: a load is what happened between two readings.
    pub fn new() -> Option<Self> {
        let query = Query::new()?;
        let engines = query.add(w!(r"\GPU Engine(*)\Utilization Percentage"))?;
        let memory = query.add(w!(r"\GPU Adapter Memory(*)\Dedicated Usage"));
        query.read();
        std::thread::sleep(Duration::from_millis(250));
        Some(Meter { query, engines, memory, card: None, work: vec![] })
    }
    pub fn sample(&mut self) -> Option<Gpu> {
        self.query.read();
        // A card has another number after its driver was reset or replaced, and the old one opens no more.
        let mut driver = self.card.as_ref().and_then(|c| Driver::open(c.luid));
        if driver.is_none() {
            self.card = strongest(cards());
            driver = self.card.as_ref().and_then(|c| Driver::open(c.luid));
        }
        let card = self.card.as_ref()?;
        self.work = self.engines.values().iter().filter_map(|(name, v)| Work::of(name, *v, &card.id)).collect();
        let used = self.memory.iter().flat_map(|m| m.values()).filter(|(name, _)| on_card(name, &card.id)).map(|(_, v)| v as u64).sum();
        let (temperature, fan) = driver.map_or((None, None), |d| d.sensors());
        Some(Gpu { name: card.name.clone(), load: busiest(self.work.iter()), used, total: card.memory, temperature, fan })
    }
    /// The programs that keep the card busy, processes of one program added together.
    pub fn top(&self, n: usize) -> Vec<Process> {
        let mut by_pid: HashMap<u32, Option<String>> = HashMap::new();
        let mut by_exe: HashMap<String, Vec<&Work>> = HashMap::new();
        for w in &self.work {
            if let Some(exe) = by_pid.entry(w.pid).or_insert_with(|| crate::util::process_path(w.pid)) {
                by_exe.entry(exe.clone()).or_default().push(w);
            }
        }
        let mut out: Vec<_> = by_exe.into_iter().map(|(exe, w)| Process { exe, load: busiest(w.into_iter()), memory: 0 }).collect();
        out.sort_by(|a, b| b.load.total_cmp(&a.load).then_with(|| a.exe.cmp(&b.exe)));
        out.truncate(n);
        out
    }
}

/// What one process did on one engine.
#[derive(Debug, PartialEq)]
struct Work {
    pid: u32,
    engine: String,
    share: f32,
}
impl Work {
    /// From a name like `pid_1234_luid_0x00000000_0x0000C8E5_phys_0_eng_0_engtype_3D`, if it is about this card.
    fn of(name: &str, percent: f64, card: &str) -> Option<Self> {
        let (pid, engine) = name.strip_prefix("pid_")?.split_once('_')?;
        on_card(engine, card).then_some(Work { pid: pid.parse().ok()?, engine: engine.into(), share: percent as f32 / 100.0 })
    }
}
fn on_card(name: &str, card: &str) -> bool {
    name.get(..card.len()).is_some_and(|n| n.eq_ignore_ascii_case(card))
}
/// The engines of a card (drawing, copying, video) work side by side. Its load is that of the busiest one, as in Task Manager.
fn busiest<'a>(work: impl Iterator<Item = &'a Work>) -> f32 {
    let mut by_engine: HashMap<&str, f32> = HashMap::new();
    for w in work {
        *by_engine.entry(&w.engine).or_default() += w.share;
    }
    by_engine.into_values().fold(0.0, f32::max).min(1.0)
}

#[derive(Default)]
struct Card {
    /// How the names of the counters call it.
    id: String,
    luid: LUID,
    name: String,
    memory: u64,
    software: bool,
}
fn cards() -> Vec<Card> {
    unsafe {
        let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() else { return vec![] };
        let all = (0..).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok());
        all.map(|d| Card {
            id: format!("luid_0x{:08X}_0x{:08X}_", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart),
            luid: d.AdapterLuid,
            name: smooth_core::sensors::short_name(&crate::util::text(&d.Description)),
            memory: d.DedicatedVideoMemory as u64,
            software: d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0,
        })
        .collect()
    }
}
/// The one games run on. Going by the load instead would make it change back and forth.
fn strongest(cards: Vec<Card>) -> Option<Card> {
    cards.into_iter().filter(|c| !c.software).max_by_key(|c| c.memory)
}

struct Driver(u32);
impl Driver {
    fn open(luid: LUID) -> Option<Self> {
        let mut o = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: luid, ..Default::default() };
        unsafe { D3DKMTOpenAdapterFromLuid(&mut o) }.is_ok().then_some(Driver(o.hAdapter))
    }
    fn ask<T: Default>(&self, what: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
        let mut out = T::default();
        let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: self.0, Type: what, pPrivateDriverData: (&raw mut out).cast(), PrivateDriverDataSize: size_of::<T>() as u32 };
        unsafe { D3DKMTQueryAdapterInfo(&mut q) }.is_ok().then_some(out)
    }
    /// Temperature and fan.
    fn sensors(&self) -> (Option<f32>, Option<u32>) {
        let Some(now) = self.ask::<D3DKMT_ADAPTER_PERFDATA>(KMTQAITYPE_ADAPTERPERFDATA) else { return (None, None) };
        // A fan that stands still, or no fan at all?
        let has_fan = || self.ask::<D3DKMT_ADAPTER_PERFDATACAPS>(KMTQAITYPE_ADAPTERPERFDATA_CAPS).is_some_and(|c| c.MaxFanRPM > 0);
        // It comes in tenths of a degree.
        (smooth_core::sensors::celsius(now.Temperature as f64 / 10.0), (now.FanRPM > 0 || has_fan()).then_some(now.FanRPM))
    }
}
impl Drop for Driver {
    fn drop(&mut self) {
        unsafe {
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: self.0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CARD: &str = "luid_0x00000000_0x0000C8E5_";

    #[test]
    fn load_is_that_of_the_busiest_engine() {
        let work: Vec<_> = [
            ("pid_1_luid_0x00000000_0x0000c8e5_phys_0_eng_0_engtype_3D", 35.0),
            ("pid_2_luid_0x00000000_0x0000C8E5_phys_0_eng_0_engtype_3D", 40.0),
            ("pid_2_luid_0x00000000_0x0000C8E5_phys_0_eng_1_engtype_Copy", 12.0),
            ("pid_3_luid_0x00000000_0x0000FFFF_phys_0_eng_0_engtype_3D", 90.0),
            ("pid_x_luid_0x00000000_0x0000C8E5_phys_0_eng_0_engtype_3D", 90.0),
            ("nonsense", 99.0),
        ]
        .into_iter()
        .filter_map(|(n, v)| Work::of(n, v, CARD))
        .collect();
        assert_eq!(work.iter().map(|w| w.pid).collect::<Vec<_>>(), [1, 2, 2]);
        // Windows writes the number of a card in one case only; ours must not matter.
        assert_eq!(busiest(work[1..].iter()), 0.4);
        assert_eq!(busiest([].iter()), 0.0);
        let many: Vec<_> = (0..9).map(|pid| Work { pid, engine: "3D".into(), share: 0.3 }).collect();
        assert_eq!(busiest(many.iter()), 1.0);
    }
    #[test]
    fn the_card_with_the_most_memory_counts() {
        let card = |name: &str, memory, software| Card { name: name.into(), memory, software, ..Default::default() };
        assert_eq!(strongest(vec![card("in the processor", 1, false), card("real", 8, false), card("drawn by hand", 99, true)]).unwrap().name, "real");
        assert!(strongest(vec![card("drawn by hand", 99, true)]).is_none());
    }
}
