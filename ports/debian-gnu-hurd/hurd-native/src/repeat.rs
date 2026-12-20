//! Bounded binary repeat analysis, following desktop Rule Explorer semantics.
use super::{Boundary, Grid};
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Repeat { pub period: u64, pub dx: isize, pub dy: isize, pub matches_generation: u64 }
struct Frame { cells: Vec<u8>, generation: u64, population: usize, rows: Vec<usize>, columns: Vec<usize> }
impl Frame {
    fn new(g: &Grid, motion: bool) -> Self {
        let mut rows = if motion { vec![0; g.h] } else { Vec::new() };
        let mut columns = if motion { vec![0; g.w] } else { Vec::new() };
        if motion {
            for (i,&v) in g.cells.iter().enumerate() { rows[i/g.w]+=usize::from(v);columns[i%g.w]+=usize::from(v); }
        }
        Self { cells:g.cells.clone(), generation:g.generation,population:g.population(),rows,columns }
    }
    fn translation(&self, old: &Self, w:usize,h:usize,motion:bool)->Option<(isize,isize)> {
        if self.population!=old.population {return None;}
        if self.cells==old.cells {return Some((0,0));}
        if !motion {return None;}
        let signed=|d:usize,n:usize|if d>=(n+1)/2 {d as isize-n as isize} else {d as isize};
        let mut best=None;
        for dy in 0..h {
            if !(0..h).all(|y|old.rows[y]==self.rows[(y+dy)%h]) {continue;}
            for dx in 0..w {
                if !(0..w).all(|x|old.columns[x]==self.columns[(x+dx)%w]) {continue;}
                let x=signed(dx,w);let y=signed(dy,h);let key=(x*x+y*y,x,y);
                if best.is_some_and(|b|key>=b){continue;}
                if (0..h).all(|row|{
                    let a=&old.cells[row*w..(row+1)*w];let dest=(row+dy)%h;
                    let b=&self.cells[dest*w..(dest+1)*w];
                    a[w-dx..]==b[..dx] && a[..w-dx]==b[dx..]
                }) {best=Some(key);}
            }
        }
        best.map(|(_,x,y)|(x,y))
    }
}
/// Up to 256 prior boards, capped at 16 MiB of cell snapshots.
/// Whole-board motion search is restricted to wrap boards <= 64x64.
pub struct RepeatWindow { frames:VecDeque<Frame>, capacity:usize, motion:bool,width:usize,height:usize }
impl RepeatWindow {
    pub fn new(g:&Grid,boundary:Boundary,motion:bool)->Result<Self,&'static str> {
        if motion&&(boundary!=Boundary::Wrap||g.w>64||g.h>64) {
            return Err("motion-aware repeats require a wrapping grid no larger than 64x64");
        }
        Ok(Self{frames:VecDeque::from([Frame::new(g,motion)]),
            capacity:(16*1024*1024/g.cells.len()).min(256),motion,width:g.w,height:g.h})
    }
    /// Start a new window when the rule, boundary or board changes.
    pub fn observe(&mut self,g:&Grid)->Result<Option<Repeat>,&'static str> {
        if g.w!=self.width||g.h!=self.height||self.frames.back().is_some_and(|f|g.generation!=f.generation.saturating_add(1)){
            return Err("repeat history must be reset after a discontinuity");
        }
        let next=Frame::new(g,self.motion);
        let result=self.frames.iter().rev().find_map(|f|next.translation(f,self.width,self.height,self.motion)
            .map(|(dx,dy)|Repeat{period:next.generation-f.generation,dx,dy,matches_generation:f.generation}));
        self.frames.push_back(next);
        if self.frames.len()>self.capacity {self.frames.pop_front();}
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*; use crate::Rule;
    #[test] fn seam_crossing_glider() {
        let mut g=Grid::new(17,13).unwrap();
        for (x,y) in [(16,11),(0,12),(15,0),(16,0),(0,0)] {g.set(x,y,true).unwrap();}
        let mut d=RepeatWindow::new(&g,Boundary::Wrap,true).unwrap();
        for i in 1..=4 {g.step(Rule::default(),Boundary::Wrap);let r=d.observe(&g).unwrap();
            if i<4 {assert!(r.is_none());}else{assert_eq!(r,Some(Repeat{period:4,dx:1,dy:1,matches_generation:0}));}}
    }
    #[test] fn b0_and_bounds() {
        let mut g=Grid::new(7,5).unwrap();let mut d=RepeatWindow::new(&g,Boundary::Fixed,false).unwrap();
        assert!(RepeatWindow::new(&g,Boundary::Fixed,true).is_err());let r=Rule::parse("B0/S").unwrap();
        g.step(r,Boundary::Fixed);assert!(d.observe(&g).unwrap().is_none());
        g.step(r,Boundary::Fixed);assert_eq!(d.observe(&g).unwrap().unwrap().period,2);assert_eq!(g.population(),0);
        assert!(d.observe(&g).is_err());let big=Grid::new(65,64).unwrap();assert!(RepeatWindow::new(&big,Boundary::Wrap,true).is_err());
    }
    #[test] fn distinct_equal_population() {
        let mut a=Grid::new(7,5).unwrap();let mut b=Grid::new(7,5).unwrap();
        for (x,y) in [(0,0),(1,1),(2,2)]{a.set(x,y,true).unwrap();}
        for (x,y) in [(0,0),(2,1),(1,2)]{b.set(x,y,true).unwrap();}
        assert_eq!(Frame::new(&b,true).translation(&Frame::new(&a,true),7,5,true),None);
    }
}
