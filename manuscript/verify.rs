//! Exact finite checks for the crossword-grid construction.
//! Build: rustc --edition=2021 -O verify.rs -o verify
use std::collections::{BTreeMap, BTreeSet};
type Cell = (usize, usize);
type Board = BTreeSet<Cell>;
fn side(i: usize) -> usize { if i % 2 == 0 { 3 } else { 1 } }
fn tip(i: usize) -> usize { if i % 2 == 0 { 4 } else { 0 } }
fn grid(r: usize) -> Board {
    assert!(r > 0);
    let mut w: Board = (0..2*r-1).map(|a| (a,2)).collect();
    for i in 0..r-1 { w.extend([(2*i,side(i)),(2*i+1,side(i)),(2*i+2,side(i)),(2*i+1,tip(i))]); }
    w
}
fn candidate(r: usize, k: usize) -> Board {
    assert!(k < r);
    let mut p = BTreeSet::from([(2*k,2)]);
    for i in 0..r-1 { p.insert((2*i+1,tip(i))); p.insert((if i<k {2*i} else {2*i+2},side(i))); }
    p
}
// Derive words only from contiguous cells, without construction-specific labels.
fn words(w: &Board, across: bool) -> Vec<Board> {
    let mut groups: BTreeMap<usize,Vec<usize>>=BTreeMap::new();
    for &(a,b) in w { let (line,pos)=if across {(a,b)} else {(b,a)}; groups.entry(line).or_default().push(pos); }
    let mut out=Vec::new();
    for (line,mut pos) in groups {
        pos.sort_unstable();
        let mut run=Board::new(); let mut prev=None;
        for p in pos {
            if prev.is_some_and(|q| q+1 != p) { out.push(run); run=Board::new(); }
            run.insert(if across {(line,p)} else {(p,line)}); prev=Some(p);
        }
        if !run.is_empty() {out.push(run);}
    }
    out
}
fn valid(w: &Board, p: &Board, across: &[Board], down: &[Board]) -> bool {
    p.is_subset(w) && across.iter().chain(down).all(|word| word.intersection(p).count()==1)
}
// Enumerate all perfect matchings independently of the indexed formula.
fn enumerate(edges: &[(usize,usize,Cell)], mut a: Vec<bool>, mut d: Vec<bool>, mut chosen: Board, out: &mut BTreeSet<Board>) {
    loop {
        if !a.iter().any(|v| *v) { assert!(!d.iter().any(|v| *v)); assert!(out.insert(chosen)); return; }
        let mut best: Option<Vec<(usize,usize,Cell)>>=None;
        for (active,across) in [(&a,true),(&d,false)] {
            for (vertex,&on) in active.iter().enumerate() {
                if !on {continue;}
                let opts: Vec<_> = edges.iter().copied().filter(|&(u,v,_)| a[u] && d[v] && if across {u==vertex} else {v==vertex}).collect();
                if opts.is_empty() {return;}
                if best.as_ref().is_none_or(|b| opts.len()<b.len()) {best=Some(opts);}
            }
        }
        let choices=best.unwrap();
        if choices.len()==1 {
            let (u,v,c)=choices[0];a[u]=false;d[v]=false;assert!(chosen.insert(c));
        } else {
            for (u,v,c) in choices {
                let mut aa=a.clone();let mut dd=d.clone();let mut pp=chosen.clone();
                aa[u]=false;dd[v]=false;assert!(pp.insert(c));enumerate(edges,aa,dd,pp,out);
            }
            return;
        }
    }
}
fn placements(w: &Board, a: &[Board], d: &[Board]) -> BTreeSet<Board> {
    if a.len()!=d.len() {return BTreeSet::new();}
    let mut edges=Vec::new();
    for &cell in w {
        let u=a.iter().position(|word| word.contains(&cell)).unwrap();
        let v=d.iter().position(|word| word.contains(&cell)).unwrap();edges.push((u,v,cell));
    }
    let mut out=BTreeSet::new();enumerate(&edges,vec![true;a.len()],vec![true;d.len()],Board::new(),&mut out);out
}
type Filling = BTreeMap<Cell, usize>;
// Enumerate nonnegative edge weights by residual word sums. No central-word formula is used.
fn fill_enum(edges: &[(usize,usize,Cell)], mut active: Vec<bool>, mut need: Vec<usize>, mut chosen: Filling, out: &mut BTreeSet<Filling>) {
    loop {
        for (i,&(u,v,_)) in edges.iter().enumerate() {
            if active[i] && (need[u]==0 || need[v]==0) {active[i]=false;}
        }
        if need.iter().all(|&n| n==0) {assert!(out.insert(chosen));return;}
        let mut best: Option<(usize,Vec<usize>)>=None;
        for (v,&n) in need.iter().enumerate() {
            if n==0 {continue;}
            let opts: Vec<_>=edges.iter().enumerate().filter(|&(i,&(u,w,_))| active[i] && (u==v || w==v)).map(|(i,_)|i).collect();
            if opts.is_empty() {return;}
            if best.as_ref().is_none_or(|(_,b)| opts.len()<b.len()) {best=Some((v,opts));}
        }
        let (vertex,opts)=best.unwrap(); let e=opts[0]; let (u,v,c)=edges[e];
        active[e]=false;
        if opts.len()==1 {
            let x=need[vertex]; if x>need[u].min(need[v]) {return;}
            need[u]-=x;need[v]-=x;assert!(chosen.insert(c,x).is_none());
        } else {
            for x in 0..=need[u].min(need[v]) {
                let mut nn=need.clone();let mut cc=chosen.clone();nn[u]-=x;nn[v]-=x;
                if x>0 {assert!(cc.insert(c,x).is_none());}
                fill_enum(edges,active.clone(),nn,cc,out);
            }
            return;
        }
    }
}
fn compositions(left:usize, parts:usize, prefix:&mut Vec<usize>, out:&mut Vec<Vec<usize>>) {
    if parts==1 {let mut v=prefix.clone();v.push(left);out.push(v);return;}
    for x in 0..=left {prefix.push(x);compositions(left-x,parts-1,prefix,out);prefix.pop();}
}
fn binom(n:usize,k:usize)->usize {(0..k).fold(1,|a,i|a*(n-i)/(i+1))}
fn main() {
    let mut indexed=0;
    for r in 1..=120 {
        let w=grid(r);let n=5.max(2*r-1);
        assert!(w.iter().all(|&(a,b)| a<n && b<n));
        let a=words(&w,true);let d=words(&w,false);
        assert_eq!(w.len(),6*r-5);assert!(a.iter().all(|word|word.len()<=3));
        let mut seen=Board::from([*w.first().unwrap()]);let mut stack:Vec<_>=seen.iter().copied().collect();
        while let Some(c)=stack.pop() {for &v in &w {if c.0.abs_diff(v.0)+c.1.abs_diff(v.1)==1 && seen.insert(v) {stack.push(v);}}}
        assert_eq!(seen,w,"edge connectedness at r={r}");
        assert!(w.iter().all(|&(a,b)|a<2*r-1 && b<5));assert_ne!(2*r,5);
        assert_eq!(a.len(),2*r-1);assert_eq!(d.len(),2*r-1);
        let expected: BTreeSet<Board>=(0..r).map(|k| candidate(r,k)).collect();assert_eq!(expected.len(),r);
        for p in &expected {assert!(valid(&w,p,&a,&d));indexed+=1;}
        let actual=placements(&w,&a,&d);assert_eq!(actual,expected,"complete placement set at r={r}");
        for p in &actual {assert!(valid(&w,p,&a,&d));}
    }
    let zero=BTreeSet::from([(0,1),(0,2),(1,0),(2,0)]);
    let a=words(&zero,true);let d=words(&zero,false);assert!(placements(&zero,&a,&d).is_empty());
    // Small controls: an empty grid, an isolated cell, a full 2x2 square.
    let empty=Board::new();assert_eq!(placements(&empty,&[],&[]).len(),1);
    let single=BTreeSet::from([(0,0)]);assert_eq!(placements(&single,&words(&single,true),&words(&single,false)).len(),1);
    let full=BTreeSet::from([(0,0),(0,1),(1,0),(1,1)]);assert_eq!(placements(&full,&words(&full,true),&words(&full,false)).len(),2);
    assert_eq!(indexed,7260);
    let mut fillings=0;
    for r in 1..=8 {let w=grid(r);let a=words(&w,true);let d=words(&w,false);
        let edges:Vec<_>=w.iter().map(|&c|(a.iter().position(|b|b.contains(&c)).unwrap(),a.len()+d.iter().position(|b|b.contains(&c)).unwrap(),c)).collect();
        for m in 0..=5 {
            let mut actual=BTreeSet::new();fill_enum(&edges,vec![true;edges.len()],vec![m;a.len()+d.len()],Filling::new(),&mut actual);
            let mut cs=Vec::new();compositions(m,r,&mut Vec::new(),&mut cs);let mut expected=BTreeSet::new();
            for parts in cs {let mut f=Filling::new();for (k,x) in parts.iter().copied().enumerate() {if x>0 {for c in candidate(r,k) {*f.entry(c).or_default()+=x;}}}
                assert!(a.iter().chain(&d).all(|word|word.iter().map(|c|f.get(c).copied().unwrap_or(0)).sum::<usize>()==m));
                for i in 0..r-1 {assert_eq!(f.get(&(2*i,side(i))).copied().unwrap_or(0),parts[i+1..].iter().sum());assert_eq!(f.get(&(2*i+2,side(i))).copied().unwrap_or(0),parts[..=i].iter().sum());}
                assert!(expected.insert(f));
            }
            assert_eq!(actual,expected,"integer filling set r={r}, m={m}");assert_eq!(actual.len(),binom(m+r-1,r-1));fillings+=actual.len();
        }
    }
    println!("PASS: maximal-run extraction and exact perfect-matching enumeration for 1 <= r <= 120.");
    println!("PASS: all 7260 indexed placements equal the complete enumerated placement sets.");
    println!("PASS: zero-count witness and empty, single-cell, full-2x2 controls.");
    println!("PASS: 6r-5 white cells, edge connectedness, across lengths <= 3 and rectangle bounds for 1 <= r <= 120.");
    println!("PASS: all {fillings} integer fillings for 1 <= r <= 8, 0 <= m <= 5 agree with word-sum enumeration, prefix sums and unique placement multiplicities.");
    println!("Arithmetic: exact integers. Universal ordinary counts: written proof and pinned Lean declarations. Corollaries: written proofs.");
}
