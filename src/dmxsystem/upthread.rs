/* Copyright 2017 Gianmarco Garrisi

This file is part of LCS.

LCS is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

LCS is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with LCS.  If not, see <http://www.gnu.org/licenses/>. */

//! This module contains the utilities to set up and control
//! an helper thread that sends to the DMX line driver the list
//! of chnnels that changed their values and the new value.
//!
//! TODO: This module should be decoupled with the comunication protocol
//! so that one can change the DMX controller and still use the program

use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::thread;
use std::io::Write;

use serial;
use serial::prelude::*;
use serial::SerialDevice;
use serial::PortSettings;

use dmxsystem::devs::*;
use dmxsystem::channel::ChVal;
#[derive(Debug)]
pub struct Updater{
    devs: Vec<Arc<SimpleLight>>,
    // data for microcontroller communication
    settings: PortSettings,
}

#[derive(Debug)]
pub struct UpThread{
    join_handle: JoinHandle<()>,
    arc: Arc<UpThreadInternals>
}

#[derive(Debug)]
pub struct UpThreadInternals {
    stop: AtomicBool,
    lock: Mutex<bool>,
    cvar: Condvar
}

impl Updater{
    pub fn set(devs: Vec<Arc<SimpleLight>>, settings: PortSettings) -> Updater{
        Updater{devs: devs, settings: settings}
    }
    pub fn start(self) -> Result<UpThread, serial::Error> {
        let arc = Arc::new(
            UpThreadInternals{
                stop: AtomicBool::default(),
                lock: Mutex::new(false),
                cvar: Condvar::default()
            }
        );
        let thr =
        {
            let controls = arc.clone();
            let mut port =  serial::open("/dev/ttyACM0")?; //add error checking
            port.configure(&self.settings)?;
            thread::spawn( move || {
                loop {
                    {
                        let ref stop = controls.stop;
                        let ref lock = controls.lock;
                        let ref cvar = controls.cvar;
                        if stop.load(Ordering::Relaxed) { break; }
                        let mut updated = lock.lock().unwrap();
                        while !*updated {
                            updated = cvar.wait(updated).unwrap();
                        }
                        *updated = false;
                    }
                    for dev in self.devs.iter()
                        .filter(|d| d.is_changed()) {
                            dev.set_updated();
                            for ChVal(ch, val) in dev.changed_ch_vals(){
                                //send couple to microcontroller
                                write!(&mut port, "{}c{}v", ch, val).unwrap();
                            }
                        }
                }
            })
        };
        Ok(UpThread{join_handle:thr, arc:arc})
    }
}

impl UpThread{
    pub fn update(&self){
        self.arc.update();
    }
    pub fn get_arc(&self) -> Arc<UpThreadInternals>{
        self.arc.clone()
    }
    pub fn stop(self){
        if let Ok(ut) = Arc::try_unwrap(self.arc){
            ut.stop();
            self.join_handle.join().unwrap();
        } else {
            //log
        }
    }
}

impl UpThreadInternals{
    pub fn update(&self){
        let mut to_update = self.lock.lock().unwrap();
        *to_update = true;
        self.cvar.notify_one();
    }
    fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
