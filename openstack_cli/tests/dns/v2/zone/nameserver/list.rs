// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

use crate::dns::v2::zone::crud::{create_zone, dns_command, entries};

#[test]
fn zone_nameservers() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let zone = create_zone();

    for (option, value) in [("--zone-id", &zone.id), ("--zone-name", &zone.name)] {
        let nameservers = entries(dns_command(&["zone", "nameserver", "list", option, value]));
        assert!(!nameservers.is_empty(), "no nameservers by {option}");
    }

    Ok(())
}
