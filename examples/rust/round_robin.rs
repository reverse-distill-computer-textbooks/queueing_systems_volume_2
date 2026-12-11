// Stable arrival ties; arrivals at slice end enter before the expired job.
use std::collections::VecDeque;
type Job = (u32, u32); // arrival, service
type Segment = (usize, u64, u64);

fn schedule(jobs: &[Job], quantum: u32) -> Result<Vec<Segment>, &'static str> {
    if quantum == 0 || jobs.iter().any(|&(_, s)| s == 0) {
        return Err("positive quantum and service required");
    }
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_unstable_by_key(|&j| (jobs[j].0, j));
    let mut remain: Vec<_> = jobs.iter().map(|j| j.1).collect();
    let (mut t, mut cursor) = (0u64, 0);
    let mut ready = VecDeque::new();
    let mut segments = Vec::new();
    let admit = |t, cursor: &mut usize, ready: &mut VecDeque<usize>| {
        while *cursor < order.len() && u64::from(jobs[order[*cursor]].0) <= t {
            ready.push_back(order[*cursor]);
            *cursor += 1;
        }
    };
    while !ready.is_empty() || cursor < order.len() {
        if ready.is_empty() { t = t.max(u64::from(jobs[order[cursor]].0)); }
        admit(t, &mut cursor, &mut ready);
        let j = ready.pop_front().unwrap();
        let duration = remain[j].min(quantum);
        let finish = t.checked_add(u64::from(duration)).ok_or("time overflow")?;
        segments.push((j, t, finish));
        t = finish;
        remain[j] -= duration;
        admit(t, &mut cursor, &mut ready);
        if remain[j] != 0 { ready.push_back(j); }
    }
    Ok(segments)
}

fn metrics(jobs: &[Job], segments: &[Segment]) -> Vec<(u64, u64)> {
    let mut first = vec![None; jobs.len()];
    let mut last = vec![0; jobs.len()];
    for &(j, a, b) in segments {
        first[j].get_or_insert(a);
        last[j] = b;
    }
    jobs.iter().enumerate().map(|(j, &(a,_))| {
        (first[j].unwrap() - u64::from(a), last[j] - u64::from(a))
    }).collect()
}

fn main() {
    let jobs = [(0,4), (2,1), (2,2)];
    let segments = schedule(&jobs, 2).unwrap();
    for &(j, start, finish) in &segments {
        println!("job {j}: [{start}, {finish})");
    }
    for (j, (response, turnaround)) in metrics(&jobs, &segments).into_iter().enumerate() {
        println!("job {j}: response={response}, turnaround={turnaround}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clock_oracle(jobs: &[Job], q: u32) -> Vec<Option<usize>> {
        let mut remain: Vec<_> = jobs.iter().map(|x| x.1).collect();
        let limit = jobs.iter().map(|x|x.0).max().unwrap_or(0) + remain.iter().sum::<u32>();
        let (mut current, mut spent) = (None::<usize>, 0);
        let (mut ready, mut slots) = (VecDeque::new(), Vec::new());
        for t in 0..limit {
            ready.extend(jobs.iter().enumerate().filter_map(|(j,&(a,_))| (a == t).then_some(j)));
            if let Some(j) = current {
                if remain[j] == 0 || spent == q {
                    if remain[j] != 0 { ready.push_back(j); }
                    current = None;
                }
            }
            if current.is_none() { current = ready.pop_front(); spent = 0; }
            slots.push(current);
            if let Some(j) = current { remain[j] -= 1; spent += 1; }
        }
        slots
    }

    #[test]
    fn exhaustive_small_traces() {
        let mut count = 0;
        for n in 0..=3 {
            for mut code in 0..9_u32.pow(n) {
                let jobs: Vec<_> = (0..n).map(|_| {
                    let digit = code % 9;
                    code /= 9;
                    (digit / 3, 1 + digit % 3)
                }).collect();
                for q in 1..=3 {
                    let segments = schedule(&jobs, q).unwrap();
                    let expected = clock_oracle(&jobs, q);
                    let mut slots = vec![None; expected.len()];
                    assert_eq!(segments.iter().map(|(_,a,b)|b-a).sum::<u64>(),
                               jobs.iter().map(|&(_,s)|u64::from(s)).sum());
                    for (j,a,b) in segments.iter().copied() {
                        assert!(u64::from(jobs[j].0) <= a && a < b && b-a <= u64::from(q));
                        for tick in &mut slots[a as usize..b as usize] {
                            assert_eq!(*tick,None);
                            *tick = Some(j);
                        }
                    }
                    assert_eq!(slots, expected);
                    let want: Vec<_> = jobs.iter().enumerate().map(|(j,&(a,_))|
                        (expected.iter().position(|x|*x==Some(j)).unwrap() as u64-u64::from(a),
                         expected.iter().rposition(|x|*x==Some(j)).unwrap() as u64+1-u64::from(a)))
                        .collect();
                    assert_eq!(metrics(&jobs,&segments),want);
                    count += 1;
                }
            }
        }
        assert_eq!(count,2460);
    }

    #[test]
    fn edges() {
        assert_eq!(schedule(&[(1,2),(2,1)],1), Ok(vec![(0,1,2),(1,2,3),(0,3,4)]));
        assert!(schedule(&[],0).is_err());
        assert!(schedule(&[(0,0)],1).is_err());
    }
}
