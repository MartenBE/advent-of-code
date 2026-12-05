// use serde::{Deserialize, Serialize};
// use serde_json::to_string;
// use std::vec::Vec;
//
// type VertexId = usize;
// type EdgeId = usize;
//
// #[derive(Serialize, Deserialize)]
// struct DirectedGraph<VertexData, EdgeData> {
//     vertices: Vec<Vertex<VertexData>>,
//     edges: Vec<Edge<EdgeData>>,
// }
//
// #[derive(Serialize, Deserialize)]
// struct Vertex<VertexData> {
//     id: VertexId,
//     edge_ids: Vec<EdgeId>, // outbound, TODO: inbound?
//     data: VertexData,
// }
//
// #[derive(Serialize, Deserialize)]
// struct Edge<EdgeData> {
//     id: EdgeId,
//     source: VertexId,
//     target: VertexId,
//     data: EdgeData,
// }
//
// impl<VertexData, EdgeData> DirectedGraph<VertexData, EdgeData> {
//     fn new() -> Self {
//         Self {
//             vertices: vec![],
//             edges: vec![],
//         }
//     }
//
//     fn add_vertex(&mut self, data: VertexData) -> VertexId {
//         let vertex_id = self.vertices.len();
//         self.vertices.push(Vertex {
//             id: vertex_id,
//             edge_ids: vec![],
//             data: data,
//         });
//
//         vertex_id
//     }
//
//     fn remove_vertex(&mut self, vertex_id: VertexId) {
//
//     }
//
//     fn add_edge(&mut self, from_vertex_id: VertexId, to_vertex_id: VertexId, data: EdgeData) -> EdgeId {
//         let edge_id = self.edges.len();
//         self.edges.push(Edge {
//             id: edge_id,
//             source: from_vertex_id,
//             target: to_vertex_id,
//             data: data,
//         });
//
//         self.vertices[from_vertex_id].edge_ids.push(edge_id);
//
//         edge_id
//     }
// }
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//     use pretty_assertions::assert_eq; // Remove in future
//
//     fn assert_json_eq(g: &DirectedGraph<String, String>, json: &str) {
//         let actual = serde_json::to_value(&g).unwrap();
//         let expected = serde_json::from_str::<serde_json::Value>(json).unwrap();
//         assert_eq!(
//             serde_json::to_string_pretty(&actual).unwrap(),
//             serde_json::to_string_pretty(&expected).unwrap()
//         );
//     }
//
//     fn create_a_directed_graph() -> DirectedGraph<String, String> {
//         let mut g: DirectedGraph<String, String> = DirectedGraph::new();
//
//         let vertex_id_a = g.add_vertex(String::from("a"));
//         let vertex_id_b = g.add_vertex(String::from("b"));
//         let vertex_id_c = g.add_vertex(String::from("c"));
//         let vertex_id_d = g.add_vertex(String::from("d"));
//
//         assert_eq!(vertex_id_a, 0);
//         assert_eq!(vertex_id_b, 1);
//         assert_eq!(vertex_id_c, 2);
//         assert_eq!(vertex_id_d, 3);
//
//         let edge_ab = g.add_edge(vertex_id_a, vertex_id_b, String::from("a->b"));
//         let edge_bc = g.add_edge(vertex_id_b, vertex_id_c, String::from("b->c"));
//         let edge_cd = g.add_edge(vertex_id_c, vertex_id_d, String::from("c->d"));
//         let edge_da = g.add_edge(vertex_id_d, vertex_id_a, String::from("d->a"));
//         let edge_bd = g.add_edge(vertex_id_b, vertex_id_d, String::from("b->d"));
//         let edge_db = g.add_edge(vertex_id_d, vertex_id_b, String::from("d->b"));
//
//         assert_eq!(edge_ab, 0);
//         assert_eq!(edge_bc, 1);
//         assert_eq!(edge_cd, 2);
//         assert_eq!(edge_da, 3);
//         assert_eq!(edge_bd, 4);
//         assert_eq!(edge_db, 5);
//
//         assert_json_eq(
//             &g,
//             r#"{
//                 "edges":
//                 [
//                     {
//                         "data": "a->b",
//                         "id": 0,
//                         "source": 0,
//                         "target": 1
//                     },
//                     {
//                         "data": "b->c",
//                         "id": 1,
//                         "source": 1,
//                         "target": 2
//                     },
//                     {
//                         "data": "c->d",
//                         "id": 2,
//                         "source": 2,
//                         "target": 3
//                     },
//                     {
//                         "data": "d->a",
//                         "id": 3,
//                         "source": 3,
//                         "target": 0
//                     },
//                     {
//                         "data": "b->d",
//                         "id": 4,
//                         "source": 1,
//                         "target": 3
//                     },
//                     {
//                         "data": "d->b",
//                         "id": 5,
//                         "source": 3,
//                         "target": 1
//                     }
//                 ],
//                 "nodes":
//                 [
//                     {
//                         "data": "a",
//                         "edge_ids": [
//                             0
//                         ],
//                         "id": 0
//                     },
//                     {
//                         "data": "b",
//                         "edge_ids": [
//                             1,
//                             4
//                         ],
//                         "id": 1
//                     },
//                     {
//                         "data": "c",
//                         "edge_ids": [
//                             2
//                         ],
//                         "id": 2
//                     },
//                     {
//                         "data": "d",
//                         "edge_ids": [
//                             3,
//                             5
//                         ],
//                         "id": 3
//                     }
//                 ]
//             }"#,
//         );
//
//         g
//     }
//
//     #[test]
//     fn test_create_a_directed_graph() {
//         create_a_directed_graph();
//     }
//
//     #[test]
//     fn test_remove_vertex() {
//         let mut g = create_a_directed_graph();
//
//         g.remove_vertex(1);
//
//         assert_json_eq(
//             &g,
//             r#"{
//                 "edges":
//                 [
//                     {
//                         "data": "c->d",
//                         "id": 2,
//                         "source": 2,
//                         "target": 3
//                     },
//                     {
//                         "data": "d->a",
//                         "id": 3,
//                         "source": 3,
//                         "target": 0
//                     }
//                 ],
//                 "nodes":
//                 [
//                     {
//                         "data": "a",
//                         "edge_ids": [
//                         ],
//                         "id": 0
//                     },
//                     {
//                         "data": "c",
//                         "edge_ids": [
//                             2
//                         ],
//                         "id": 2
//                     },
//                     {
//                         "data": "d",
//                         "edge_ids": [
//                             3
//                         ],
//                         "id": 3
//                     }
//                 ]
//             }"#,
//         );
//     }
// }
