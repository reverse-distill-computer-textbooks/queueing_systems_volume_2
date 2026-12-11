// Allocate spare integer capacity for a toy pair of independent M/M/1 links.
fn allocate(a: [u64;2], spare: u64) -> Result<[u64;2], &'static str> {
    if a.iter().any(|x| !(1..=1000).contains(x)) || !(2..=1000).contains(&spare) {
        return Err("rates and spare capacity must be in range");
    }
    let [mut x,mut y]=[1,1];
    for _ in 2..spare {
        if a[1]*x*(x+1)>a[0]*y*(y+1) {y+=1;} else {x+=1;}
    }
    Ok([x,y])
}

fn main() {
    let a=[2,8]; let [x,y]=allocate(a,6).unwrap();
    println!("Spare capacity: {:?}",[x,y]);
    println!("Mean total occupancy: {:.6}",a[0] as f64/x as f64+a[1] as f64/y as f64);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cost([a,b]:[u64;2], [x,y]:[u64;2]) -> (u64,u64) {(a*y+b*x,x*y)}
    #[test]
    fn every_small_split() {
        let mut cases=0;
        for a in 1..=12 {for b in 1..=12 {for spare in 2..=25 {
            let p=allocate([a,b],spare).unwrap();
            assert_eq!(p.iter().sum::<u64>(),spare);
            let (n,d)=cost([a,b],p);
            for j in 1..spare {
                let (rn,rd)=cost([a,b],[j,spare-j]);
                assert!(n*rd <= rn*d);
            }
            assert!((n as f64/d as f64)+1e-12>=(f64::sqrt(a as f64)+f64::sqrt(b as f64)).powi(2)/spare as f64);
            cases+=1;
        }}}
        assert_eq!(cases,3456);
    }
    #[test]
    fn deterministic_ties_and_invalid() {
        assert_eq!(allocate([1,1],3),Ok([2,1]));
        assert!(allocate([0,1],3).is_err());
        assert!(allocate([1,1],1).is_err());
        assert_eq!(allocate([2,8],6),Ok([2,4]));
    }
}
