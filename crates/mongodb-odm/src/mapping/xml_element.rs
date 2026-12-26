//! `SimpleXMLElement` over an XML document that the library read.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the elements of a document share it"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::dom::{self, Document, LoadOptions, NodeId, NodeType};

/// An element of a mapping file: a node of its parsed document. As in
/// `SimpleXML`, `$element->name` and iteration see the child elements that
/// have no namespace prefix, `$element['name']` the attributes without
/// one, and `(string) $element` the element's own text.
#[derive(Clone, Debug)]
pub struct XmlElement {
    document: Arc<Document>,
    node: NodeId,
}

impl XmlElement {
    /// `simplexml_load_string($source)`: `None` for what does not load.
    pub fn load(source: &[u8]) -> Option<Self> {
        let document = dom::load_xml(source, LoadOptions::default())
            .ok()?
            .document?;
        let node = document.document_element()?;
        Some(Self {
            document: Arc::new(document),
            node,
        })
    }

    /// The document of the element.
    pub(crate) fn document(&self) -> &Document {
        &self.document
    }

    fn at(&self, node: NodeId) -> Self {
        Self {
            document: Arc::clone(&self.document),
            node,
        }
    }

    /// `getName()`.
    pub fn get_name(&self) -> &str {
        self.document.local_name(self.node).unwrap_or_default()
    }

    /// `$element[$name]`: the value of the attribute without a prefix.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attributes()
            .find(|(attribute, _)| *attribute == name)
            .map(|(_, value)| value)
    }

    /// `$element->attributes()`: the names and the values.
    pub fn attributes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.document
            .attributes(self.node)
            .iter()
            .filter(|attribute| attribute.prefix.is_none())
            .map(|attribute| (attribute.local_name.as_str(), attribute.value.as_str()))
    }

    /// `(string) $element[$name]`.
    pub fn string(&self, name: &str) -> &str {
        self.attr(name).unwrap_or_default()
    }

    /// `$element->children()`: the child elements without a prefix.
    pub fn children(&self) -> impl Iterator<Item = Self> {
        self.document
            .children(self.node)
            .iter()
            .filter(|&&child| {
                self.document.node_type(child) == NodeType::Element
                    && self.document.prefix(child).is_none()
            })
            .map(|&child| self.at(child))
    }

    /// `$element->$name`, iterated: the child elements of that name.
    pub fn children_named(&self, name: &str) -> impl Iterator<Item = Self> {
        self.children()
            .filter(move |child| child.get_name() == name)
    }

    /// `$element->$name` for one element: the first of them.
    pub fn child(&self, name: &str) -> Option<Self> {
        self.children_named(name).next()
    }

    /// `$element->$parent->$name`, iterated.
    pub(crate) fn grandchildren(&self, parent: &str, name: &str) -> Vec<Self> {
        self.child(parent)
            .map(|parent| parent.children_named(name).collect())
            .unwrap_or_default()
    }

    /// `(string) $element`: its text and CDATA children.
    pub fn text(&self) -> String {
        self.document
            .children(self.node)
            .iter()
            .filter(|&&child| {
                matches!(
                    self.document.node_type(child),
                    NodeType::Text | NodeType::CData
                )
            })
            .filter_map(|&child| self.document.node_value(child))
            .collect()
    }
}
