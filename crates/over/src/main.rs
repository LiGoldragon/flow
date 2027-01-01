//! Once, in the place of a Nexus that is down: of the store of a Flow before 1.20.0, one
//! of this, with the names of the list that is given. The one before is left as it is.

use std::env::args_os;
use std::fs::read_to_string;
use std::io;

use flow_nexus::{By, Matrix, Remembering, Tabling};
use translator::Worded;

mod former;
#[rustfmt::skip]
#[path = "generated/names.rs"]
mod names;

use former::{Former, Remembered};
use names::Names;

fn main() -> io::Result<()> {
    let list = args_os().nth(1).unwrap_or_default();
    let names = Names::read(&read_to_string(list)?);
    let names = names.map_err(|error| io::Error::other(error.word()))?;
    let mut former = Former::read()?;
    for renaming in names.0.iter().flat_map(|named| &named.renaming_vector) {
        let (today, new) = (&renaming.today.0, &renaming.new.0);
        match former.rows.place(By::Address(today)) {
            Ok(place) => {
                let renamed = former.rows.rename(place, new);
                renamed.map_err(|refusal| io::Error::other(refusal.word()))?;
                println!("{} is {}", today.word(), new.word());
            }
            Err(_) => println!("{} is in the list, and not here", today.word()),
        }
    }
    let addresses = former.rows.iter();
    let addresses = addresses.filter_map(|row| row.permaflow.address_option.as_ref());
    for address in addresses.filter(|address| address.domain_option.is_none()) {
        println!("{} is not in the list, and stays so", address.word());
    }
    Matrix::make(former.rows, former.begun, former.stands)
}
