use raylib::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EdgeType {
    Directed,
    Undirected,
}

pub struct Node {
    id: usize,
    position: Vector2,
    color: Color,
    radius: f32,
    edge_indices: Vec<usize>,
}

impl Node {
    pub fn new(id: usize, position: Vector2, color: Color, radius: f32) -> Self {
        Node {
            id,
            position,
            color,
            radius,
            edge_indices: Vec::new(),
        }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn position(&self) -> Vector2 {
        self.position
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn edge_indices(&self) -> &Vec<usize> {
        &self.edge_indices
    }

    pub fn set_position(&mut self, position: Vector2) {
        self.position = position;
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_radius(&mut self, radius: f32) {
        self.radius = radius;
    }

    pub fn add_edge_index(&mut self, edge_id: usize) {
        self.edge_indices.push(edge_id);
    }

    pub fn remove_edge_index(&mut self, edge_id: usize) {
        self.edge_indices.retain(|&eid| eid != edge_id);
    }
}

pub struct Label {
    id: usize,
    position: Vector2,
    color: Color,
    text: String,
    font_size: i32,
}

impl Label {
    pub fn new(id: usize, position: Vector2, color: Color, text: String, font_size: i32) -> Self {
        Label {
            id,
            position,
            color,
            text,
            font_size,
        }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn position(&self) -> Vector2 {
        self.position
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn text(&self) -> &String {
        &self.text
    }

    pub fn font_size(&self) -> i32 {
        self.font_size
    }

    pub fn set_position(&mut self, position: Vector2) {
        self.position = position;
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_font_size(&mut self, font_size: i32) {
        self.font_size = font_size;
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }
}

pub struct Edge {
    id: usize,
    color: Color,
    thickness: f32,
    edge_type: EdgeType,
    source_node_id: usize,
    target_node_id: usize,
}

impl Edge {
    pub fn new(
        id: usize,
        color: Color,
        thickness: f32,
        edge_type: EdgeType,
        source_node_id: usize,
        target_node_id: usize,
    ) -> Self {
        Edge {
            id,
            color,
            thickness,
            edge_type,
            source_node_id,
            target_node_id,
        }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn thickness(&self) -> f32 {
        self.thickness
    }

    pub fn edge_type(&self) -> EdgeType {
        self.edge_type
    }

    pub fn source_node_id(&self) -> usize {
        self.source_node_id
    }

    pub fn target_node_id(&self) -> usize {
        self.target_node_id
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_thickness(&mut self, thickness: f32) {
        self.thickness = thickness;
    }

    pub fn set_edge_type(&mut self, edge_type: EdgeType) {
        self.edge_type = edge_type;
    }
}

pub struct Graph {
    nodes: Vec<Node>,
    labels: Vec<Label>,
    edges: Vec<Edge>,
    next_node_id: usize,
    next_label_id: usize,
    next_edge_id: usize,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            nodes: Vec::new(),
            labels: Vec::new(),
            edges: Vec::new(),
            next_node_id: 0,
            next_label_id: 0,
            next_edge_id: 0,
        }
    }

    pub fn nodes(&self) -> &Vec<Node> {
        &self.nodes
    }

    pub fn labels(&self) -> &Vec<Label> {
        &self.labels
    }

    pub fn edges(&self) -> &Vec<Edge> {
        &self.edges
    }

    pub fn nodes_mut(&mut self) -> &mut Vec<Node> {
        &mut self.nodes
    }

    pub fn edges_mut(&mut self) -> &mut Vec<Edge> {
        &mut self.edges
    }

    pub fn for_each_node<P, T, F>(&mut self, pred: P, if_true: T, if_false: F)
    where
        P: Fn(usize) -> bool,
        T: Fn(&mut Node),
        F: Fn(&mut Node),
    {
        let n = self.nodes.len();
        for i in 0..n {
            if pred(i) {
                if_true(&mut self.nodes[i])
            } else {
                if_false(&mut self.nodes[i])
            }
        }
    }

    pub fn add_node(&mut self, position: Vector2, color: Color, radius: Option<f32>) -> usize {
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.nodes
            .push(Node::new(id, position, color, radius.unwrap_or(30.0)));
        id
    }

    pub fn add_label(
        &mut self,
        position: Vector2,
        color: Color,
        text: String,
        font_size: Option<i32>,
    ) -> usize {
        let id = self.next_label_id;
        self.next_label_id += 1;
        self.labels.push(Label::new(
            id,
            position,
            color,
            text,
            font_size.unwrap_or(20),
        ));
        id
    }

    pub fn add_edge(
        &mut self,
        source_id: usize,
        target_id: usize,
        edge_type: EdgeType,
        color: Color,
        thickness: Option<f32>,
    ) -> usize {
        let id = self.next_edge_id;
        self.next_edge_id += 1;

        if let Some(source_node) = self.nodes.iter_mut().find(|n| n.id() == source_id) {
            source_node.add_edge_index(id);
        }
        if let Some(target_node) = self.nodes.iter_mut().find(|n| n.id() == target_id) {
            target_node.add_edge_index(id);
        }

        self.edges.push(Edge::new(
            id,
            color,
            thickness.unwrap_or(2.0),
            edge_type,
            source_id,
            target_id,
        ));
        id
    }

    pub fn find_node_at(&self, position: Vector2) -> Option<usize> {
        for node in &self.nodes {
            let dx = position.x - node.position().x;
            let dy = position.y - node.position().y;
            if (dx * dx + dy * dy) <= node.radius() * node.radius() {
                return Some(node.id());
            }
        }
        None
    }

    pub fn find_label_at(&self, position: Vector2) -> Option<usize> {
        for label in &self.labels {
            let width = (label.text().len() as f32) * 10.0;
            let height = label.font_size() as f32;
            if position.x >= label.position().x - width / 2.0
                && position.x <= label.position().x + width / 2.0
                && position.y >= label.position().y - height / 2.0
                && position.y <= label.position().y + height / 2.0
            {
                return Some(label.id());
            }
        }
        None
    }

    pub fn find_edge_at(&self, position: Vector2, threshold: f32) -> Option<usize> {
        for edge in &self.edges {
            let source = self.nodes.iter().find(|n| n.id() == edge.source_node_id());
            let target = self.nodes.iter().find(|n| n.id() == edge.target_node_id());

            if let (Some(s), Some(t)) = (source, target) {
                let (x1, y1) = (s.position().x, s.position().y);
                let (x2, y2) = (t.position().x, t.position().y);

                let dist = super::utils::point_to_line_distance(
                    position,
                    Vector2 { x: x1, y: y1 },
                    Vector2 { x: x2, y: y2 },
                );
                if dist < threshold + edge.thickness() {
                    return Some(edge.id());
                }
            }
        }
        None
    }

    pub fn set_node_color(&mut self, node_id: usize, color: Color) {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id() == node_id) {
            node.set_color(color);
        }
    }

    pub fn set_label_color(&mut self, label_id: usize, color: Color) {
        if let Some(label) = self.labels.iter_mut().find(|l| l.id() == label_id) {
            label.set_color(color);
        }
    }

    pub fn set_edge_color(&mut self, edge_id: usize, color: Color) {
        if let Some(edge) = self.edges.iter_mut().find(|e| e.id() == edge_id) {
            edge.set_color(color);
        }
    }

    pub fn increase_node_size(&mut self, node_id: usize) {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id() == node_id) {
            let new_radius = (node.radius() + 5.0).min(100.0);
            node.set_radius(new_radius);
        }
    }

    pub fn decrease_node_size(&mut self, node_id: usize) {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id() == node_id) {
            let new_radius = (node.radius() - 5.0).max(10.0);
            node.set_radius(new_radius);
        }
    }

    pub fn increase_label_size(&mut self, label_id: usize) {
        if let Some(label) = self.labels.iter_mut().find(|l| l.id() == label_id) {
            let new_font_size = (label.font_size() + 4).min(60);
            label.set_font_size(new_font_size);
        }
    }

    pub fn decrease_label_size(&mut self, label_id: usize) {
        if let Some(label) = self.labels.iter_mut().find(|l| l.id() == label_id) {
            let new_font_size = (label.font_size() - 4).max(8);
            label.set_font_size(new_font_size);
        }
    }

    pub fn increase_edge_thickness(&mut self, edge_id: usize) {
        if let Some(edge) = self.edges.iter_mut().find(|e| e.id() == edge_id) {
            let new_thickness = (edge.thickness() + 1.0).min(10.0);
            edge.set_thickness(new_thickness);
        }
    }

    pub fn decrease_edge_thickness(&mut self, edge_id: usize) {
        if let Some(edge) = self.edges.iter_mut().find(|e| e.id() == edge_id) {
            let new_thickness = (edge.thickness() - 1.0).max(1.0);
            edge.set_thickness(new_thickness);
        }
    }

    pub fn move_node(&mut self, node_id: usize, new_position: Vector2) {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id() == node_id) {
            node.set_position(new_position);
        }
    }

    pub fn move_label(&mut self, label_id: usize, new_position: Vector2) {
        if let Some(label) = self.labels.iter_mut().find(|l| l.id() == label_id) {
            label.set_position(new_position);
        }
    }

    pub fn delete_node(&mut self, node_id: usize) {
        let edge_indices: Vec<usize> = self
            .nodes
            .iter()
            .find(|n| n.id() == node_id)
            .map(|n| n.edge_indices().clone())
            .unwrap_or_default();

        for edge_id in &edge_indices {
            self.edges.retain(|e| e.id() != *edge_id);
        }

        for node in &mut self.nodes {
            for edge_id in &edge_indices {
                node.remove_edge_index(*edge_id);
            }
        }

        self.nodes.retain(|n| n.id() != node_id);
    }

    pub fn delete_edge(&mut self, edge_id: usize) {
        if self.edges.iter().any(|e| e.id() == edge_id) {
            for node in &mut self.nodes {
                node.remove_edge_index(edge_id);
            }
        }
        self.edges.retain(|e| e.id() != edge_id);
    }

    pub fn delete_label(&mut self, label_id: usize) {
        self.labels.retain(|l| l.id() != label_id);
    }

    pub fn save_to_file(&self, filename: &str) -> std::io::Result<()> {
        let mut content = String::new();
        content.push_str("GRAPH\n");

        for node in &self.nodes {
            content.push_str(&format!(
                "NODE {} {} {} {} {}\n",
                node.id(),
                node.position().x,
                node.position().y,
                node.radius(),
                super::utils::color_to_hex(node.color())
            ));
        }

        for label in &self.labels {
            let escaped_text = label.text().replace('\\', "\\\\").replace('\n', "\\n");
            content.push_str(&format!(
                "LABEL {} {} {} {} {} {}\n",
                label.id(),
                label.position().x,
                label.position().y,
                label.font_size(),
                super::utils::color_to_hex(label.color()),
                escaped_text
            ));
        }

        for edge in &self.edges {
            let type_char = match edge.edge_type() {
                EdgeType::Directed => 'D',
                EdgeType::Undirected => 'U',
            };
            content.push_str(&format!(
                "EDGE {} {} {} {} {} {} {}\n",
                edge.id(),
                edge.source_node_id(),
                edge.target_node_id(),
                type_char,
                edge.thickness(),
                edge.color().a,
                super::utils::color_to_hex(edge.color())
            ));
        }

        content.push_str("END\n");
        std::fs::write(filename, content)
    }

    pub fn load_from_file(&mut self, filename: &str) -> std::io::Result<()> {
        let data = std::fs::read_to_string(filename)?;
        let mut new_nodes: Vec<Node> = Vec::new();
        let mut new_labels: Vec<Label> = Vec::new();
        let mut new_edges: Vec<Edge> = Vec::new();
        let mut next_node_id = 0;
        let mut next_label_id = 0;
        let mut next_edge_id = 0;

        for line in data.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "NODE" => {
                    if parts.len() >= 5 {
                        let id: usize = parts[1].parse().unwrap_or(0);
                        let x: f32 = parts[2].parse().unwrap_or(0.0);
                        let y: f32 = parts[3].parse().unwrap_or(0.0);
                        let radius: f32 = parts[4].parse().unwrap_or(30.0);
                        let color = super::utils::hex_to_color(parts[5]);

                        new_nodes.push(Node::new(id, Vector2 { x, y }, color, radius));
                        next_node_id = next_node_id.max(id + 1);
                    }
                }
                "LABEL" => {
                    if parts.len() >= 7 {
                        let id: usize = parts[1].parse().unwrap_or(0);
                        let x: f32 = parts[2].parse().unwrap_or(0.0);
                        let y: f32 = parts[3].parse().unwrap_or(0.0);
                        let font_size: i32 = parts[4].parse().unwrap_or(20);
                        let color = super::utils::hex_to_color(parts[5]);
                        let text = parts[6..]
                            .join(" ")
                            .replace("\\n", "\n")
                            .replace("\\\\", "\\");

                        new_labels.push(Label::new(id, Vector2 { x, y }, color, text, font_size));
                        next_label_id = next_label_id.max(id + 1);
                    }
                }
                "EDGE" => {
                    if parts.len() >= 7 {
                        let id: usize = parts[1].parse().unwrap_or(0);
                        let source: usize = parts[2].parse().unwrap_or(0);
                        let target: usize = parts[3].parse().unwrap_or(0);
                        let edge_type = if parts[4] == "D" {
                            EdgeType::Directed
                        } else {
                            EdgeType::Undirected
                        };
                        let thickness: f32 = parts[5].parse().unwrap_or(2.0);
                        let _alpha: u8 = parts[6].parse().unwrap_or(255);
                        let color = super::utils::hex_to_color(parts[7]);

                        if let Some(source_node) = new_nodes.iter_mut().find(|n| n.id() == source) {
                            source_node.add_edge_index(id);
                        }
                        if let Some(target_node) = new_nodes.iter_mut().find(|n| n.id() == target) {
                            target_node.add_edge_index(id);
                        }

                        new_edges.push(Edge::new(id, color, thickness, edge_type, source, target));
                        next_edge_id = next_edge_id.max(id + 1);
                    }
                }
                _ => {}
            }
        }

        self.nodes = new_nodes;
        self.labels = new_labels;
        self.edges = new_edges;
        self.next_node_id = next_node_id;
        self.next_label_id = next_label_id;
        self.next_edge_id = next_edge_id;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_color() -> Color {
        Color::new(255, 0, 0, 255)
    }

    fn test_position() -> Vector2 {
        Vector2::new(100.0, 200.0)
    }

    mod node {
        use super::*;

        #[test]
        fn test_new() {
            let node = Node::new(1, test_position(), test_color(), 30.0);
            assert_eq!(node.id(), 1);
            assert_eq!(node.position(), test_position());
            assert_eq!(node.color(), test_color());
            assert_eq!(node.radius(), 30.0);
            assert!(node.edge_indices().is_empty());
        }

        #[test]
        fn test_setters() {
            let mut node = Node::new(1, test_position(), test_color(), 30.0);

            let new_pos = Vector2::new(50.0, 60.0);
            node.set_position(new_pos);
            assert_eq!(node.position(), new_pos);

            let new_color = Color::new(0, 255, 0, 255);
            node.set_color(new_color);
            assert_eq!(node.color(), new_color);

            node.set_radius(50.0);
            assert_eq!(node.radius(), 50.0);
        }

        #[test]
        fn test_edge_index_management() {
            let mut node = Node::new(1, test_position(), test_color(), 30.0);

            node.add_edge_index(5);
            node.add_edge_index(10);
            assert_eq!(node.edge_indices().len(), 2);
            assert!(node.edge_indices().contains(&5));
            assert!(node.edge_indices().contains(&10));

            node.remove_edge_index(5);
            assert_eq!(node.edge_indices().len(), 1);
            assert!(!node.edge_indices().contains(&5));
            assert!(node.edge_indices().contains(&10));
        }
    }

    mod label {
        use super::*;

        #[test]
        fn test_new() {
            let label = Label::new(1, test_position(), test_color(), "Hello".to_string(), 20);
            assert_eq!(label.id(), 1);
            assert_eq!(label.position(), test_position());
            assert_eq!(label.color(), test_color());
            assert_eq!(label.text(), "Hello");
            assert_eq!(label.font_size(), 20);
        }

        #[test]
        fn test_setters() {
            let mut label = Label::new(1, test_position(), test_color(), "Hello".to_string(), 20);

            let new_pos = Vector2::new(50.0, 60.0);
            label.set_position(new_pos);
            assert_eq!(label.position(), new_pos);

            let new_color = Color::new(0, 255, 0, 255);
            label.set_color(new_color);
            assert_eq!(label.color(), new_color);

            label.set_text("World".to_string());
            assert_eq!(label.text(), "World");

            label.set_font_size(30);
            assert_eq!(label.font_size(), 30);
        }
    }

    mod edge {
        use super::*;

        #[test]
        fn test_new() {
            let edge = Edge::new(1, test_color(), 2.0, EdgeType::Directed, 5, 10);
            assert_eq!(edge.id(), 1);
            assert_eq!(edge.color(), test_color());
            assert_eq!(edge.thickness(), 2.0);
            assert_eq!(edge.edge_type(), EdgeType::Directed);
            assert_eq!(edge.source_node_id(), 5);
            assert_eq!(edge.target_node_id(), 10);
        }

        #[test]
        fn test_setters() {
            let mut edge = Edge::new(1, test_color(), 2.0, EdgeType::Directed, 5, 10);

            let new_color = Color::new(0, 255, 0, 255);
            edge.set_color(new_color);
            assert_eq!(edge.color(), new_color);

            edge.set_thickness(5.0);
            assert_eq!(edge.thickness(), 5.0);
        }
    }

    mod graph {
        use super::*;
        use tempfile::NamedTempFile;

        fn create_test_graph() -> Graph {
            let mut graph = Graph::new();
            let pos1 = Vector2::new(100.0, 100.0);
            let pos2 = Vector2::new(200.0, 200.0);
            graph.add_node(pos1, Color::RED, Some(30.0));
            graph.add_node(pos2, Color::BLUE, Some(30.0));
            graph
        }

        #[test]
        fn test_new() {
            let graph = Graph::new();
            assert!(graph.nodes().is_empty());
            assert!(graph.labels().is_empty());
            assert!(graph.edges().is_empty());
        }

        #[test]
        fn test_add_node() {
            let mut graph = Graph::new();
            let id = graph.add_node(test_position(), test_color(), Some(30.0));
            assert_eq!(id, 0);
            assert_eq!(graph.nodes().len(), 1);

            let id2 = graph.add_node(Vector2::new(50.0, 60.0), Color::BLUE, None);
            assert_eq!(id2, 1);
            assert_eq!(graph.nodes().len(), 2);

            let node = &graph.nodes()[0];
            assert_eq!(node.id(), 0);
            assert_eq!(node.radius(), 30.0);
        }

        #[test]
        fn test_add_label() {
            let mut graph = Graph::new();
            let id = graph.add_label(test_position(), test_color(), "Test".to_string(), Some(20));
            assert_eq!(id, 0);
            assert_eq!(graph.labels().len(), 1);

            let id2 = graph.add_label(
                Vector2::new(50.0, 60.0),
                Color::BLUE,
                "Test2".to_string(),
                None,
            );
            assert_eq!(id2, 1);
            assert_eq!(graph.labels().len(), 2);

            let label = &graph.labels()[0];
            assert_eq!(label.id(), 0);
            assert_eq!(label.font_size(), 20);
        }

        #[test]
        fn test_add_edge() {
            let mut graph = create_test_graph();
            let edge_id = graph.add_edge(0, 1, EdgeType::Directed, Color::GREEN, Some(3.0));
            assert_eq!(edge_id, 0);
            assert_eq!(graph.edges().len(), 1);

            let edge = &graph.edges()[0];
            assert_eq!(edge.id(), 0);
            assert_eq!(edge.source_node_id(), 0);
            assert_eq!(edge.target_node_id(), 1);
            assert_eq!(edge.thickness(), 3.0);

            let node0 = &graph.nodes()[0];
            assert!(node0.edge_indices().contains(&0));
            let node1 = &graph.nodes()[1];
            assert!(node1.edge_indices().contains(&0));
        }

        #[test]
        fn test_find_node_at() {
            let mut graph = Graph::new();
            graph.add_node(Vector2::new(100.0, 100.0), Color::RED, Some(30.0));

            assert_eq!(graph.find_node_at(Vector2::new(100.0, 100.0)), Some(0));
            assert_eq!(graph.find_node_at(Vector2::new(100.0, 120.0)), Some(0));
            assert_eq!(graph.find_node_at(Vector2::new(100.0, 150.0)), None);
            assert_eq!(graph.find_node_at(Vector2::new(50.0, 50.0)), None);
        }

        #[test]
        fn test_find_label_at() {
            let mut graph = Graph::new();
            graph.add_label(
                Vector2::new(100.0, 100.0),
                Color::RED,
                "Test".to_string(),
                Some(20),
            );

            assert_eq!(graph.find_label_at(Vector2::new(100.0, 100.0)), Some(0));
            assert_eq!(graph.find_label_at(Vector2::new(80.0, 90.0)), Some(0));
            assert_eq!(graph.find_label_at(Vector2::new(150.0, 100.0)), None);
        }

        #[test]
        fn test_find_edge_at() {
            let mut graph = create_test_graph();
            graph.add_edge(0, 1, EdgeType::Undirected, Color::GREEN, Some(2.0));

            assert_eq!(graph.find_edge_at(Vector2::new(150.0, 150.0), 5.0), Some(0));
            assert_eq!(graph.find_edge_at(Vector2::new(50.0, 50.0), 5.0), None);
            assert_eq!(graph.find_edge_at(Vector2::new(250.0, 250.0), 5.0), None);
        }

        #[test]
        fn test_set_node_color() {
            let mut graph = create_test_graph();
            graph.set_node_color(0, Color::GREEN);
            assert_eq!(graph.nodes()[0].color(), Color::GREEN);

            graph.set_node_color(999, Color::GREEN);
            assert_eq!(graph.nodes()[0].color(), Color::GREEN);
        }

        #[test]
        fn test_set_label_color() {
            let mut graph = Graph::new();
            graph.add_label(
                Vector2::new(100.0, 100.0),
                Color::RED,
                "Test".to_string(),
                Some(20),
            );
            graph.set_label_color(0, Color::GREEN);
            assert_eq!(graph.labels()[0].color(), Color::GREEN);
        }

        #[test]
        fn test_set_edge_color() {
            let mut graph = create_test_graph();
            graph.add_edge(0, 1, EdgeType::Directed, Color::RED, None);
            graph.set_edge_color(0, Color::BLUE);
            assert_eq!(graph.edges()[0].color(), Color::BLUE);
        }

        #[test]
        fn test_increase_decrease_node_size() {
            let mut graph = create_test_graph();
            let original_radius = graph.nodes()[0].radius();

            graph.increase_node_size(0);
            assert_eq!(graph.nodes()[0].radius(), original_radius + 5.0);

            graph.decrease_node_size(0);
            assert_eq!(graph.nodes()[0].radius(), original_radius);
        }

        #[test]
        fn test_node_size_limits() {
            let mut graph = Graph::new();
            graph.add_node(Vector2::new(100.0, 100.0), Color::RED, Some(10.0));

            for _ in 0..20 {
                graph.increase_node_size(0);
            }
            assert_eq!(graph.nodes()[0].radius(), 100.0);

            for _ in 0..20 {
                graph.decrease_node_size(0);
            }
            assert_eq!(graph.nodes()[0].radius(), 10.0);
        }

        #[test]
        fn test_increase_decrease_label_size() {
            let mut graph = Graph::new();
            graph.add_label(
                Vector2::new(100.0, 100.0),
                Color::RED,
                "Test".to_string(),
                Some(20),
            );
            let original_size = graph.labels()[0].font_size();

            graph.increase_label_size(0);
            assert_eq!(graph.labels()[0].font_size(), original_size + 4);

            graph.decrease_label_size(0);
            assert_eq!(graph.labels()[0].font_size(), original_size);
        }

        #[test]
        fn test_increase_decrease_edge_thickness() {
            let mut graph = create_test_graph();
            graph.add_edge(0, 1, EdgeType::Directed, Color::RED, Some(2.0));
            let original_thickness = graph.edges()[0].thickness();

            graph.increase_edge_thickness(0);
            assert_eq!(graph.edges()[0].thickness(), original_thickness + 1.0);

            graph.decrease_edge_thickness(0);
            assert_eq!(graph.edges()[0].thickness(), original_thickness);
        }

        #[test]
        fn test_move_node() {
            let mut graph = create_test_graph();
            let new_pos = Vector2::new(300.0, 400.0);
            graph.move_node(0, new_pos);
            assert_eq!(graph.nodes()[0].position(), new_pos);
        }

        #[test]
        fn test_move_label() {
            let mut graph = Graph::new();
            graph.add_label(
                Vector2::new(100.0, 100.0),
                Color::RED,
                "Test".to_string(),
                Some(20),
            );
            let new_pos = Vector2::new(300.0, 400.0);
            graph.move_label(0, new_pos);
            assert_eq!(graph.labels()[0].position(), new_pos);
        }

        #[test]
        fn test_delete_node() {
            let mut graph = create_test_graph();
            graph.add_edge(0, 1, EdgeType::Directed, Color::RED, None);

            graph.delete_node(0);

            assert_eq!(graph.nodes().len(), 1);
            assert!(graph.edges().is_empty());
        }

        #[test]
        fn test_delete_edge() {
            let mut graph = create_test_graph();
            graph.add_edge(0, 1, EdgeType::Directed, Color::RED, None);

            graph.delete_edge(0);

            assert_eq!(graph.edges().len(), 0);
            let node = &graph.nodes()[0];
            assert!(node.edge_indices().is_empty());
        }

        #[test]
        fn test_save_and_load() {
            let mut graph = create_test_graph();
            graph.add_label(
                Vector2::new(150.0, 150.0),
                Color::YELLOW,
                "Test".to_string(),
                Some(24),
            );
            graph.add_edge(0, 1, EdgeType::Directed, Color::PURPLE, Some(4.0));

            let temp_file = NamedTempFile::new().unwrap();
            let path = temp_file.path().to_str().unwrap();
            graph.save_to_file(path).unwrap();

            let mut new_graph = Graph::new();
            new_graph.load_from_file(path).unwrap();

            assert_eq!(new_graph.nodes().len(), 2);
            assert_eq!(new_graph.labels().len(), 1);
            assert_eq!(new_graph.edges().len(), 1);

            let node = &new_graph.nodes()[0];
            assert_eq!(node.position(), Vector2::new(100.0, 100.0));
            assert_eq!(node.radius(), 30.0);

            let label = &new_graph.labels()[0];
            assert_eq!(label.text(), "Test");
            assert_eq!(label.font_size(), 24);

            let edge = &new_graph.edges()[0];
            assert_eq!(edge.edge_type(), EdgeType::Directed);
            assert_eq!(edge.thickness(), 4.0);
        }

        #[test]
        fn test_load_from_invalid_file() {
            let mut graph = Graph::new();
            let result = graph.load_from_file("/nonexistent/file.txt");
            assert!(result.is_err());
        }
    }
}
