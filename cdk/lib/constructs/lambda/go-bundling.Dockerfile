FROM public.ecr.aws/amazonlinux/amazonlinux:2023

# Install Go and native gcc (arm64 host builds natively for linux/arm64)
RUN dnf install -y golang gcc tar gzip && \
    dnf clean all

# Set the GOCACHE
ENV GOPATH=/go
ENV GOCACHE=$GOPATH/.cache/go-build
ENV GOPROXY=direct

# Ensure all users can write to GOPATH
RUN mkdir -p $GOPATH && chmod -R 777 $GOPATH

CMD [ "go" ]
