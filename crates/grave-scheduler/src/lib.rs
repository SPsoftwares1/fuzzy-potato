//! Grave Scheduler: bounded, fixed-size worker pool with explicit shutdown.
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
type Job = Box<dyn FnOnce() + Send + 'static>;
enum Message { Run(Job), Stop }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchedulerClosed;
impl std::fmt::Display for SchedulerClosed { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("scheduler is closed")} }
impl std::error::Error for SchedulerClosed {}
pub struct Scheduler { sender:Option<mpsc::SyncSender<Message>>,workers:Vec<JoinHandle<()>> }
impl Scheduler {
 pub fn new(worker_count:usize,queue_capacity:usize)->Result<Self,&'static str>{if worker_count==0{return Err("worker_count must be nonzero");}let(sender,receiver)=mpsc::sync_channel::<Message>(queue_capacity);let receiver=Arc::new(Mutex::new(receiver));let mut workers=Vec::with_capacity(worker_count);for _ in 0..worker_count{let r=Arc::clone(&receiver);workers.push(thread::spawn(move||loop{let message={let guard=r.lock().unwrap_or_else(|p|p.into_inner());guard.recv()};match message{Ok(Message::Run(job))=>{let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));},Ok(Message::Stop)|Err(_)=>break}}));}Ok(Self{sender:Some(sender),workers})}
 pub fn submit<F>(&self,job:F)->Result<(),SchedulerClosed>where F:FnOnce()+Send+'static{self.sender.as_ref().ok_or(SchedulerClosed)?.send(Message::Run(Box::new(job))).map_err(|_|SchedulerClosed)}
 pub fn shutdown(&mut self){if let Some(sender)=self.sender.take(){for _ in 0..self.workers.len(){if sender.send(Message::Stop).is_err(){break;}}}for worker in self.workers.drain(..){let _=worker.join();}}
 pub fn worker_count(&self)->usize{self.workers.len()}
}
impl Drop for Scheduler{fn drop(&mut self){self.shutdown();}}
#[cfg(test)]mod tests{use super::*;use std::sync::atomic::{AtomicUsize,Ordering};
#[test]fn rejects_zero_workers(){assert!(Scheduler::new(0,1).is_err());}
#[test]fn drains_jobs(){let mut p=Scheduler::new(3,8).unwrap();let n=Arc::new(AtomicUsize::new(0));for _ in 0..64{let c=Arc::clone(&n);p.submit(move||{c.fetch_add(1,Ordering::SeqCst);}).unwrap();}p.shutdown();assert_eq!(n.load(Ordering::SeqCst),64);}
#[test]fn panic_isolated(){let mut p=Scheduler::new(1,2).unwrap();let n=Arc::new(AtomicUsize::new(0));p.submit(||panic!("task panic")).unwrap();let c=Arc::clone(&n);p.submit(move||{c.fetch_add(1,Ordering::SeqCst);}).unwrap();p.shutdown();assert_eq!(n.load(Ordering::SeqCst),1);}
#[test]fn idempotent_shutdown(){let mut p=Scheduler::new(2,1).unwrap();p.shutdown();p.shutdown();assert_eq!(p.worker_count(),0);}
#[test]fn zero_capacity(){let mut p=Scheduler::new(1,0).unwrap();let n=Arc::new(AtomicUsize::new(0));let c=Arc::clone(&n);p.submit(move||{c.fetch_add(1,Ordering::SeqCst);}).unwrap();p.shutdown();assert_eq!(n.load(Ordering::SeqCst),1);}
}