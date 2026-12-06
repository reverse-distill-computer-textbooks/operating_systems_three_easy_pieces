use std::{collections::{HashMap, VecDeque}, env, fs, io::Write, path::PathBuf,
          process::{self, Command}, sync::{mpsc, Arc, Mutex}, thread};

fn intro() {
    let mut cell = 0;
    let (a, b) = (cell, cell);
    cell = a + 1;
    assert_eq!(cell, 1);
    cell = b + 1;
    assert_eq!(cell, 1);
}

fn process_demo() {
    let output = Command::new(env::current_exe().unwrap()).arg("--child").output().unwrap();
    assert_eq!(output.stdout, b"child ready\n");
    assert_eq!(output.status.code(), Some(7));
}

fn ticks(bursts: &[usize], quantum: usize) -> (Vec<usize>, Vec<usize>) {
    assert!(quantum > 0 && bursts.iter().all(|&n| n > 0));
    let mut queue: VecDeque<_> = bursts.iter().copied().enumerate().collect();
    let mut clock = 0;
    let mut first = vec![None; bursts.len()];
    let mut done = vec![0; bursts.len()];
    while let Some((job, left)) = queue.pop_front() {
        first[job].get_or_insert(clock);
        let run = left.min(quantum);
        clock += run;
        if left > run { queue.push_back((job, left - run)); }
        else { done[job] = clock; }
    }
    (first.into_iter().map(Option::unwrap).collect(), done)
}

fn cpu() {
    assert_eq!(ticks(&[8, 2, 1], 8), (vec![0, 8, 10], vec![8, 10, 11]));
    assert_eq!(ticks(&[8, 2, 1], 2), (vec![0, 2, 4], vec![11, 4, 5]));
    assert_eq!(ticks(&[], 2), (vec![], vec![]));
}

fn choose(weights: &[usize], mut ticket: usize) -> Option<usize> {
    for (i, &w) in weights.iter().enumerate() {
        if ticket < w { return Some(i); }
        ticket -= w;
    }
    None
}

fn tickets() {
    let selected: Vec<_> = (0..6).map(|i| choose(&[2, 3, 1], i).unwrap()).collect();
    assert_eq!(selected, [0, 0, 1, 1, 1, 2]);
    assert_eq!(choose(&[0, 2], 0), Some(1));
    assert_eq!(choose(&[0, 2], 2), None);
}

fn translate(va: usize, table: &HashMap<usize, (usize, bool)>, page_size: usize)
    -> Option<(usize, bool)> {
    table.get(&(va / page_size))
        .map(|&(frame, writable)| (frame * page_size + va % page_size, writable))
}

fn memory() {
    let a = HashMap::from([(2, (9, false))]);
    let b = HashMap::from([(2, (4, true))]);
    assert_eq!(translate(0x2345, &a, 4096), Some((0x9345, false)));
    assert_eq!(translate(0x2345, &b, 4096), Some((0x4345, true)));
    assert_eq!(translate(0x2fff, &a, 4096), Some((0x9fff, false)));
    assert_eq!(translate(0x3000, &a, 4096), None);
}

fn misses(trace: &[u32], frames: usize, lru: bool) -> usize {
    let mut cache = VecDeque::new();
    let mut faults = 0;
    for &page in trace {
        if let Some(pos) = cache.iter().position(|&v| v == page) {
            if lru {
                cache.remove(pos);
                cache.push_back(page);
            }
        } else {
            faults += 1;
            if cache.len() == frames { cache.pop_front(); }
            cache.push_back(page);
        }
    }
    faults
}

fn paging() {
    let trace = [1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5];
    assert_eq!([3, 4].map(|f| misses(&trace, f, false)), [9, 10]);
    assert_eq!([3, 4].map(|f| misses(&trace, f, true)), [10, 8]);
}

fn threads() {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..4).map(|_| {
        let counter = Arc::clone(&counter);
        thread::spawn(move || {
            for _ in 0..250 { *counter.lock().unwrap() += 1; }
        })
    }).collect();
    for handle in handles { handle.join().unwrap(); }
    assert_eq!(*counter.lock().unwrap(), 1000);
}

fn queue() {
    let (tx, rx) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for n in [2, 3, 5] { tx.send(n).unwrap(); }
    });
    let observed: Vec<_> = rx.into_iter().collect(); // stream ends at sender drop
    producer.join().unwrap();
    assert_eq!(observed, [2, 3, 5]);
}

fn events() {
    let mut pending = [VecDeque::from([10, 20, 30]), VecDeque::from([8]), VecDeque::new()];
    let mut ready: VecDeque<_> = (0..pending.len()).filter(|&i| !pending[i].is_empty()).collect();
    let mut observed = Vec::new();
    while let Some(i) = ready.pop_front() {
        observed.push((i, pending[i].pop_front().unwrap()));
        if !pending[i].is_empty() { ready.push_back(i); }
    }
    assert_eq!(observed, [(0, 10), (1, 8), (0, 20), (0, 30)]);
}

fn distance(mut head: i32, order: &[i32]) -> u32 {
    order.iter().map(|&next| {
        let delay = head.abs_diff(next);
        head = next;
        delay
    }).sum()
}

fn disk() {
    assert_eq!(distance(50, &[10, 80, 45, 52]), 152);
    assert_eq!(distance(50, &[52, 80, 45, 10]), 100);
}

fn raid() {
    let (a, b, c) = (0x5A_u8, 0x91_u8, 0xE3_u8);
    let p = a ^ b ^ c;
    assert_eq!((p ^ b ^ c, p ^ a ^ c, p ^ a ^ b), (a, b, c));
}

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn files() {
    let base = env::temp_dir();
    let d = (0..1000_usize).find_map(|i| {
        let p = base.join(format!("ostep-lab-{}-{i}", process::id()));
        match fs::create_dir(&p) {
            Ok(()) => Some(TempDir(p)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(err) => panic!("cannot create lab directory: {err}"),
        }
    }).expect("temporary-directory names exhausted");
    let old = d.0.join("current");
    let next = d.0.join("next");
    fs::write(&old, b"before").unwrap();
    let mut staged = fs::File::create(&next).unwrap();
    staged.write_all(b"after").unwrap();
    staged.sync_all().unwrap();
    drop(staged);
    fs::rename(&next, &old).unwrap();
    assert_eq!(fs::read(&old).unwrap(), b"after");
    assert!(!next.exists());
}

#[derive(Clone, Copy)]
enum Entry { Prepare(u32), Commit }

fn recover(log: &[Entry]) -> u32 {
    let (mut stable, mut pending) = (0, None);
    for &event in log {
        match event {
            Entry::Prepare(item) => pending = Some(item),
            Entry::Commit => if let Some(item) = pending.take() { stable = item; },
        }
    }
    stable
}

fn journal() {
    use Entry::{Commit, Prepare};
    let events = [Prepare(13), Commit, Prepare(21), Commit];
    let states: Vec<_> = (0..=events.len()).map(|i| recover(&events[..i])).collect();
    assert_eq!(states, [0, 0, 13, 13, 21]);
}

fn flash() {
    let log = [("alpha", 1), ("beta", 2), ("alpha", 3)];
    let loc: HashMap<_, _> = log.iter().enumerate().map(|(i, &(key, _))| (key, i)).collect();
    let live: Vec<_> = log.iter().copied().enumerate()
        .filter_map(|(i, record)| (loc[record.0] == i).then_some(record)).collect();
    assert_eq!(live, [("beta", 2), ("alpha", 3)]);
}

fn retry() {
    let (mut server_count, mut receipts) = (0, HashMap::new());
    let mut increment = |id| {
        *receipts.entry(id).or_insert_with(|| {
            server_count += 1;
            server_count
        })
    };
    let _ = increment(11);
    assert_eq!(increment(11), 1);
    assert_eq!(increment(12), 2);
    assert_eq!(server_count, 2);
}

const LABS: &[(&str, fn())] = &[
    ("intro", intro), ("process", process_demo), ("cpu", cpu), ("tickets", tickets),
    ("memory", memory), ("paging", paging), ("threads", threads), ("queue", queue),
    ("events", events), ("disk", disk), ("raid", raid), ("files", files),
    ("journal", journal), ("flash", flash), ("retry", retry),
];

fn main() {
    let mode = env::args().nth(1).unwrap_or_else(|| "all".into());
    if mode == "--child" {
        println!("child ready");
        process::exit(7);
    }
    let mut matched = false;
    for &(name, lab) in LABS {
        if mode == "all" || mode == name {
            matched = true;
            lab();
            println!("{name}: ok");
        }
    }
    if !matched {
        eprintln!("unknown lab: {mode}");
        process::exit(2);
    }
}
