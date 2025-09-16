use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Md5Digest(String);

impl Md5Digest {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Md5Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub struct Md5Sink {
    context: md5::Context,
}

impl Md5Sink {
    pub fn new() -> Self {
        Self {
            context: md5::Context::new(),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.context.consume(data);
    }

    pub fn finalize(self) -> Md5Digest {
        let digest = self.context.finalize();
        Md5Digest::new(format!("{:x}", digest))
    }
}
