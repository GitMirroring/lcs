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

extern crate lcs;
extern crate gtk;
extern crate gtk_sys;
extern crate gdk;
extern crate ordermap;

use std::rc::Rc;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use gtk::prelude::*;
use gtk::{ToolButton, Button, Dialog, Box};
use gtk::{Builder, ApplicationWindow, MenuItem, Grid, ButtonBox};
use gtk::{Entry, Label, ComboBoxText, Orientation, Statusbar, Adjustment};

use gdk::enums::key;

use ordermap::OrderMap;

use lcs::dmxsystem::universe::Universe;

struct State {
    names: OrderMap<String, usize>, //put this inside universe?
    universe: Universe,
}

/* the following constants contains the glade sources as strings. Change the argument of include_str! if the path of the files changes */
const GLADE_SRC: &'static str=include_str!("GUI.glade");
const ADD_LIGHT_DIALOG_SRC: &'static str=include_str!("add_light_dialog.glade");

fn main() {

    //Suggestion: put application state in a struct and then Rc<RefCell<struct>>
    //let names: Rc<RefCell<HashMap<String, usize>>> = Rc::new(RefCell::new(HashMap::new()));
    //let u = Rc::new(RefCell::new(Universe::new()));
    //let fullscreen = Rc::new(Cell::new(false));

    let state = Rc::new(RefCell::new(State{ names: OrderMap::new(), universe: Universe::new()}));
    let fullscreen = Rc::new(Cell::new(false));
    //let app;
    //if let ok(tmp) = Application::new(None::<&str>, gio::APPLICATION_FLAGS_NONE) {
    //    app = tmp;
    //} else {
    //    panic!("Fatal error! Unable to create Gtk Application")
    //}
    
    if gtk::init().is_err(){
        panic!("Fatal error! Unable to initialize Graphic Interface")
    }

    let builder = Builder::new();
    builder.add_from_string(GLADE_SRC).unwrap();

    let window: ApplicationWindow = builder.get_object("main").unwrap();
    /* Status bar*/
    let stat: Statusbar = builder.get_object("stat").unwrap();

    /* About dialog */
    let tmp_menuitem: MenuItem = builder.get_object("about_menu").unwrap();
    let tmp_dialog: Dialog = builder.get_object("about").unwrap();
    let tmp_d = tmp_dialog.clone();
    tmp_dialog.connect_close(move |_|{
        tmp_d.hide();
    });
    tmp_menuitem.connect_activate(move |_| {
        tmp_dialog.run();
        tmp_dialog.hide();
    });

    let tmp_button: ToolButton = builder.get_object("add_light_btn").unwrap();
    let state2 = state.clone();
    let s2 = stat.clone();
    let w2 = window.clone();
    tmp_button.connect_clicked(move |_| {
        add_light(&w2, s2.clone(), state2.clone());
    });

    
    //after the first time the button gets broken!

    let tmp_menuitem: MenuItem = builder.get_object("quit_menuitem").unwrap();
    tmp_menuitem.connect_activate(|_| {
        gtk::main_quit();
    });

    /* "splash" screen */
    let tmp_dialog: Dialog = builder.get_object("welcome").unwrap();
    let tmp_d = tmp_dialog.clone();
    tmp_dialog.connect_close(move |_| {
        tmp_d.hide();
    });
    
    window.connect_delete_event(|_,_| {
        gtk::main_quit();
        Inhibit(false)
    });
    let w = window.clone();
    window.connect_key_press_event(move |_,key| {
        if key.get_keyval() == key::F11 {
            if fullscreen.get() {
                fullscreen.set(false);
                w.unfullscreen();
            } else {
                fullscreen.set(true);
                w.fullscreen();
            }
        }
        Inhibit(false)
    });
    window.show_all();
    tmp_dialog.run();
    tmp_dialog.hide();

    let contid = stat.get_context_id("Ready");
    stat.push(contid, "Ready");
    gtk::main();

    //let l = u.add_light("Par1".to_string(), 1, 4);
    
}

fn add_light(main_window: &ApplicationWindow, status_bar: Statusbar, state: Rc<RefCell<State>>){

    let builder = Builder::new();
    builder.add_from_string(ADD_LIGHT_DIALOG_SRC).unwrap();

    let add_dialog: Dialog = builder.get_object("add_light_dialog").unwrap();

    //add transient parent
    add_dialog.set_transient_for(Some(main_window));
    
    let tmp_d = add_dialog.clone();
    add_dialog.connect_close(move |_| {
        tmp_d.destroy();
    });
    let tmp_d = add_dialog.clone();
    builder.get_object::<Button>("add_light_cancel").unwrap().connect_clicked(move |_| {
        tmp_d.destroy();
    });
    let tmp_d = add_dialog.clone();
    add_dialog.connect_delete_event(move |_,_|{
        tmp_d.destroy();
        Inhibit(false)
    });

    let tmp_d = add_dialog.clone();
    let first_ch_adj: Adjustment = builder.get_object("adjustment1").unwrap();
    let num_of_chs: Adjustment = builder.get_object("adjustment2").unwrap();
    let name: Entry = builder.get_object("light_name").unwrap();
    let bttn: Button = builder.get_object("add_light_ok").unwrap();
    bttn.connect_clicked(move |_| {
//error[E0477]: the type `[closure@src/main.rs:156:75: 234:6 first_ch_adj:gtk::Adjustment, num_of_chs:gtk::Adjustment, name:gtk::Entry, names:&mut std::collections::HashMap<std::string::String, usize>, tmp_d:gtk::Dialog, universe:std::rc::Rc<std::cell::RefCell<lcs::dmxsystem::universe::Universe>>, status_bar:gtk::Statusbar]` does not fulfill the required lifetime
//   --> src/main.rs:156:59
//    |
//156 |     builder.get_object::<Button>("add_light_ok").unwrap().connect_clicked(move |_| {
//    |                                                           ^^^^^^^^^^^^^^^
//    |
//    = note: type must outlive the static lifetime
        let first_channel = first_ch_adj.get_value() as u16;
        let number_of_channels = num_of_chs.get_value() as u16;
        let id;
        {
            if let Some(name) = name.get_text() {
                if state.borrow().names.contains_key(&name) {
                    //error dialog (name must be unique) and go to prev step
                    return;
                } else {
                    let ref mut names = state.borrow_mut().names;
                    id = names.len();
                    names.insert(name, id);
                }
            } else {
                //error dialog and go to prev step
                return; //??
            }
        }
        //hide window
        //tmp_d.hide();
        //clear window
        if let Some(ref child) = tmp_d.get_child(){
            tmp_d.remove(child);
            child.destroy();
        }
        //draw next phase
        let mut decorations = Vec::with_capacity(number_of_channels as usize);
        let g = Grid::new();
        let b = Box::new(Orientation::Vertical, 10);
        let butt_box = ButtonBox::new(Orientation::Horizontal);
        let ok_button = Button::new_from_stock(gtk_sys::GTK_STOCK_OK);
        let cancel_button = Button::new_from_stock(gtk_sys::GTK_STOCK_CANCEL);
        {
            let tmp_d = tmp_d.clone();
            cancel_button.connect_clicked(move |_| {tmp_d.destroy()});
        }
        butt_box.add(&cancel_button);
        butt_box.add(&ok_button);
        butt_box.set_layout(gtk::ButtonBoxStyle::End);
        for i in 0..number_of_channels as i32{
            let ch_name = Label::new(Some(format!("Channel {}", i+1).as_str()));
            g.attach(&ch_name,    0, i, 1, 1);
            let decoration = ComboBoxText::new();
            decoration.append_text("Dimmer coarse");
            decoration.append_text("Dimmer fine");
            decoration.append_text("Red");
            decoration.append_text("Green");
            decoration.append_text("Blue");
            g.attach(&decoration, 1, i, 1, 1);
            decorations.push(decoration);
        }
        {
            let tmp_d = tmp_d.clone();
            let status_bar = status_bar.clone();
            let state = state.clone();
            let decorations = Rc::new(decorations);
            ok_button.connect_clicked(move |_| {
                let l = state.borrow_mut().universe.add_light(first_channel, number_of_channels);
                for (i, decoration) in decorations.iter().enumerate() {
                    if let Some(string) = decoration.get_active_text() {
                        match string.as_str() {
                            "Dimmer coarse" => /* look for fine */ state.borrow_mut().universe.add_dimmer(id, i as u16),
                            "Dimmer fine"   => /* look for coarse */{},
                            "Red"           => /* look for green, blue */{},
                            "green"         => /* look for red, blue */{},
                            "blue"          => /* look for red, green */{},
                            &_ => {}
                        }
                    }
                }
                /* at the end apply all decorations to light */
                let contid = status_bar.get_context_id("Add light");
                status_bar.push(contid, "Light added");
                tmp_d.destroy();
            });
        }
        let vp = gtk::Viewport::new(None, None);
        vp.add(&g);
        let sw = gtk::ScrolledWindow::new(None, None);
        b.add(&vp);
        b.add(&butt_box);
        sw.add(&b);
        tmp_d.add(&sw);
        //show window
        tmp_d.show_all();
        tmp_d.run();
    });

    add_dialog.run();
}
