//! The performance counters of Windows, which Task Manager reads too.
use windows::core::PCWSTR;
use windows::Win32::System::Performance::*;

/// Counters that are read at the same moment.
pub struct Query(PDH_HQUERY);
/// Lives no longer than the query it was added to, so keep the two together.
pub struct Counter(PDH_HCOUNTER);

impl Query {
    pub fn new() -> Option<Self> {
        let mut q = PDH_HQUERY::default();
        (unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut q) } == 0).then_some(Query(q))
    }
    /// By its English name, whatever language Windows is in.
    pub fn add(&self, path: PCWSTR) -> Option<Counter> {
        let mut c = PDH_HCOUNTER::default();
        (unsafe { PdhAddEnglishCounterW(self.0, path, 0, &mut c) } == 0).then_some(Counter(c))
    }
    pub fn read(&self) -> bool {
        unsafe { PdhCollectQueryData(self.0) == 0 }
    }
}
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

/// Without the second part everything ends at 100.
const NUMBER: PDH_FMT = PDH_FMT(PDH_FMT_DOUBLE.0 | 0x8000);
/// "Valid" and "valid and new".
fn valid(status: u32) -> bool {
    status <= 1
}

impl Counter {
    /// Shares of time need two readings before there is a value.
    pub fn value(&self) -> Option<f64> {
        let mut v = PDH_FMT_COUNTERVALUE::default();
        unsafe { (PdhGetFormattedCounterValue(self.0, NUMBER, None, &mut v) == 0 && valid(v.CStatus)).then_some(v.Anonymous.doubleValue) }
    }
    /// The values of a counter with a `*`, by the name of what they are about. Those at zero are left out: most are.
    pub fn values(&self) -> Vec<(String, f64)> {
        let (mut bytes, mut n) = (0, 0);
        unsafe {
            if PdhGetFormattedCounterArrayW(self.0, NUMBER, &mut bytes, &mut n, None) != PDH_MORE_DATA {
                return vec![];
            }
            // The names are in the same buffer, behind the rows.
            let mut rows = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())];
            if PdhGetFormattedCounterArrayW(self.0, NUMBER, &mut bytes, &mut n, Some(rows.as_mut_ptr())) != 0 {
                return vec![];
            }
            let rows = rows.iter().take(n as usize).filter(|r| valid(r.FmtValue.CStatus) && r.FmtValue.Anonymous.doubleValue > 0.0);
            rows.filter_map(|r| Some((r.szName.to_string().ok()?, r.FmtValue.Anonymous.doubleValue))).collect()
        }
    }
}
