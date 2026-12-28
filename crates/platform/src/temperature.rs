//! Performance Data Helper reads the local ACPI thermal zones without an external monitor.
use smooth_core::temperature::{self, Reading};
use windows::core::*;
use windows::Win32::System::Performance::*;

pub struct Monitor {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    scale: i32,
}

impl Drop for Monitor {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

impl Monitor {
    pub fn open() -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut monitor = Self { query, counter: PDH_HCOUNTER::default(), scale: 1 };
            for (path, scale) in [(w!(r"\Thermal Zone Information(*)\High Precision Temperature"), 1), (w!(r"\Thermal Zone Information(*)\Temperature"), 10)] {
                if PdhAddEnglishCounterW(query, path, 0, &mut monitor.counter) == 0 {
                    monitor.scale = scale;
                    return Some(monitor);
                }
            }
            None
        }
    }

    pub fn read(&self) -> Option<Reading> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0, 0);
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LONG, &mut bytes, &mut count, None) != PDH_MORE_DATA || bytes == 0 || bytes > 1024 * 1024 {
                return None;
            }
            // PDH places both the aligned items and their UTF-16 names in this buffer.
            let n = (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>());
            let mut items = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); n];
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LONG, &mut bytes, &mut count, Some(items.as_mut_ptr())) != 0 {
                return None;
            }
            temperature::select(items.get(..count as usize)?.iter().filter_map(|item| {
                if item.szName.is_null() || !matches!(item.FmtValue.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
                    return None;
                }
                Some((item.szName.to_string().ok()?, item.FmtValue.Anonymous.longValue.checked_mul(self.scale)?))
            }))
        }
    }
}
