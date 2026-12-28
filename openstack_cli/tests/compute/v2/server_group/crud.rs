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

use crate::support::{Cleanup, osc, run, run_fail, run_json, unique_name};

#[test]
fn roundtrip() {
    let name = unique_name();

    let mut create = osc();
    create.args(["compute", "server-group", "create264", "--name", &name]);
    create.args(["--policy", "anti-affinity", "--max-server-per-host", "2"]);
    let group = run_json(create);
    let id = group["id"].as_str().expect("group has an ID");
    let mut delete = osc();
    delete.args(["compute", "server-group", "delete", id]);
    let cleanup = Cleanup::new(delete);

    assert_eq!(group["rules"]["max_server_per_host"], 2, "{group}");

    for key in [id, &name] {
        let mut show = osc();
        show.args(["compute", "server-group", "show", key]);
        assert_eq!(run_json(show)["id"], id);
    }

    let mut list = osc();
    list.args(["compute", "server-group", "list"]);
    let groups = run_json(list);
    let groups = groups.as_array().expect("list returns an array");
    assert!(groups.iter().any(|x| x["id"] == id));

    drop(cleanup);

    let mut delete = osc();
    delete.args(["compute", "server-group", "delete", id]);
    assert!(run_fail(delete).contains("404"));
}

#[test]
fn delete_output() {
    let mut create = osc();
    create.args(["compute", "server-group", "create264"]);
    create.args(["--name", &unique_name(), "--policy", "affinity"]);
    let group = run_json(create);

    let mut delete = osc();
    delete.args(["compute", "server-group", "delete"]);
    delete.arg(group["id"].as_str().expect("group has an ID"));

    assert!(run(delete).stdout.is_empty());
}
